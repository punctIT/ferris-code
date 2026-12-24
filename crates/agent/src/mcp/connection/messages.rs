use serde_json::{Value, json};

pub const MODERN: &str = "2026-07-28";
pub const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub const TOOLS_CHANGED: &str = "notifications/tools/list_changed";

pub const NO_METHOD: i64 = -32601;
pub const OTHER_HEADERS: i64 = -32020;
const MISSING_ABILITY: i64 = -32021;
pub const OTHER_VERSION: i64 = -32022;

#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub code: i64,
    pub message: String,
    pub data: Value,
}

impl Refusal {
    fn read(error: &Value) -> Self {
        let message = error["message"].as_str().unwrap_or_default();
        Self {
            code: error["code"].as_i64().unwrap_or_default(),
            message: message.trim().to_owned(),
            data: error["data"].clone(),
        }
    }

    pub fn is_modern(&self) -> bool {
        [OTHER_HEADERS, MISSING_ABILITY, OTHER_VERSION].contains(&self.code)
    }

    pub fn knows(&self, version: &str) -> bool {
        let known = self.data["supported"].as_array();
        known.is_some_and(|known| known.iter().any(|v| v == version))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Answer {
        id: Option<u64>,
        result: Result<Value, Refusal>,
    },
    Request {
        id: Value,
        method: String,
    },
    Notice {
        method: String,
    },
}

impl Heard {
    pub fn all(bytes: &[u8]) -> Vec<Self> {
        match serde_json::from_slice(bytes) {
            Ok(Value::Array(several)) => several.iter().filter_map(Self::read).collect(),
            Ok(one) => Self::read(&one).into_iter().collect(),
            Err(_) => Vec::new(),
        }
    }

    fn read(message: &Value) -> Option<Self> {
        let message = message.as_object()?;
        let id = message.get("id").filter(|id| !id.is_null());
        if let Some(method) = message.get("method").and_then(Value::as_str) {
            let method = method.to_owned();
            return Some(match id {
                Some(id) => Self::Request {
                    id: id.clone(),
                    method,
                },
                None => Self::Notice { method },
            });
        }
        let result = match (message.get("result"), message.get("error")) {
            (_, Some(error)) if !error.is_null() => Err(Refusal::read(error)),
            (Some(result), _) => Ok(result.clone()),
            _ => return None,
        };
        let id = id.and_then(|id| id.as_u64().or_else(|| id.as_str()?.parse().ok()));
        Some(Self::Answer { id, result })
    }
}

pub fn request(id: u64, method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

pub fn notice(method: &str, params: &Value) -> Value {
    if params.is_null() {
        json!({ "jsonrpc": "2.0", "method": method })
    } else {
        json!({ "jsonrpc": "2.0", "method": method, "params": params })
    }
}

pub fn cancelled(id: u64) -> Value {
    let params = json!({ "requestId": id, "reason": "No longer needed" });
    notice("notifications/cancelled", &params)
}

pub fn reply(id: &Value, method: &str) -> Value {
    if method == "ping" {
        return json!({ "jsonrpc": "2.0", "id": id, "result": {} });
    }
    let error = json!({ "code": NO_METHOD, "message": "Method not found" });
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_message_is_known() {
        let read = |text: &str| Heard::all(text.as_bytes());
        let answer = read(r#"{"jsonrpc":"2.0","id":3,"result":{"a":1}}"#);
        let expected = Heard::Answer {
            id: Some(3),
            result: Ok(json!({ "a": 1 })),
        };
        assert_eq!(answer, std::slice::from_ref(&expected));
        let both = r#"[{"jsonrpc":"2.0","id":"3","result":{"a":1}},
            {"jsonrpc":"2.0","method":"notifications/message"}]"#;
        let method = "notifications/message".to_owned();
        assert_eq!(read(both), [expected, Heard::Notice { method }]);
        let asked = read(r#"{"jsonrpc":"2.0","id":"x","method":"ping"}"#);
        let (id, method) = (json!("x"), "ping".to_owned());
        assert_eq!(asked, [Heard::Request { id, method }]);
        for noise in ["Listening on port 80", "", "3", "{}", r#"{"id":1}"#] {
            assert_eq!(read(noise), [], "{noise}");
        }
    }

    #[test]
    fn a_refusal_says_what_the_server_knows() {
        let text = r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32022,"message":" No ",
            "data":{"supported":["2025-11-25"],"requested":"2026-07-28"}}}"#;
        let heard = Heard::all(text.as_bytes());
        let [
            Heard::Answer {
                id: None,
                result: Err(refusal),
            },
        ] = &heard[..]
        else {
            panic!("not a refusal: {heard:?}");
        };
        assert!(refusal.is_modern() && refusal.message == "No");
        assert!(refusal.knows("2025-11-25") && !refusal.knows(MODERN));
    }

    #[test]
    fn only_a_ping_is_answered() {
        assert_eq!(reply(&json!(7), "ping")["result"], json!({}));
        let other = reply(&json!("a"), "sampling/createMessage");
        assert_eq!(other["error"]["code"], NO_METHOD);
        assert_eq!(other["id"], "a");
    }
}
