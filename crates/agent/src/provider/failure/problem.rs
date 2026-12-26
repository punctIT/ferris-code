use std::time::Duration;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::provider::failure::plan::NOT_SUPPORTED;
use crate::provider::transport::rate_limits;

#[derive(Debug, Clone, PartialEq, Default)]
pub(in crate::provider) struct Problem {
    pub message: String,
    pub code: String,
    details: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Refusal {
    One { error: Problem },
    Many(Vec<Refusal>),
    Bare(Problem),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Detailed(Box<Detailed>),
    Text(String),
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Detailed {
    message: Option<Value>,
    detail: Option<Value>,
    metadata: Option<Value>,
    code: Option<Value>,
    param: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    status: Option<String>,
    details: Option<Vec<Value>>,
}

impl<'de> Deserialize<'de> for Problem {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(match Written::deserialize(from)? {
            Written::Detailed(written) => {
                let Detailed {
                    message,
                    detail,
                    metadata,
                    code,
                    param,
                    kind,
                    status,
                    details,
                } = *written;
                let details = details.unwrap_or_default();
                let number = code.as_ref().and_then(Value::as_u64);
                let code = code.as_ref().and_then(Value::as_str).map(str::to_owned);
                let code = reason(&details).or(code).or(status).or(kind);
                let code = code.or(number.map(|number| number.to_string()));
                let deeper = metadata
                    .as_ref()
                    .and_then(|about| from_behind(&about["raw"]));
                let message = message.or(detail).as_ref().and_then(words);
                let mut message = deeper.or(message).unwrap_or_default();
                let code = code.unwrap_or_default();
                let param = param.filter(|name| code == NOT_SUPPORTED && !message.contains(name));
                if let Some(name) = param {
                    message = format!("{message} ({name})").trim_start().to_owned();
                }
                Self {
                    message,
                    code,
                    details,
                }
            }
            Written::Text(message) => Self {
                message,
                ..Self::default()
            },
        })
    }
}

fn words(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Array(list) => words(list.first()?),
        Value::Object(fields) => ["msg", "message", "detail"]
            .iter()
            .find_map(|name| words(fields.get(*name)?)),
        _ => None,
    }
}

fn from_behind(raw: &Value) -> Option<String> {
    let raw = raw.as_str()?;
    let message = Problem::read(raw.as_bytes()).message;
    Some(message).filter(|message| !message.is_empty())
}

fn reason(details: &[Value]) -> Option<String> {
    let per_day = |violation: &Value| {
        let id = violation["quotaId"].as_str();
        id.is_some_and(|id| id.contains("PerDay"))
    };
    let mut violations = details.iter().filter_map(|d| d["violations"].as_array());
    if violations.any(|list| list.iter().any(per_day)) {
        return Some("quota_exceeded".into());
    }
    let mut reasons = details.iter().filter_map(|d| d["reason"].as_str());
    reasons.next().map(str::to_owned)
}

impl Refusal {
    fn problem(self) -> Option<Problem> {
        match self {
            Self::One { error } => Some(error),
            Self::Many(list) => list.into_iter().next()?.problem(),
            Self::Bare(problem) => Some(problem),
        }
    }
}

impl Problem {
    pub(in crate::provider) fn read(body: &[u8]) -> Self {
        let refusal = serde_json::from_slice::<Refusal>(body).ok();
        refusal.and_then(Refusal::problem).unwrap_or_else(|| {
            let text = str::from_utf8(body).unwrap_or_default().trim();
            let words = !text.starts_with(['<', '{', '[']);
            Self {
                message: if words {
                    text.to_owned()
                } else {
                    String::new()
                },
                ..Self::default()
            }
        })
    }

    pub(in crate::provider) fn wait(&self) -> Option<Duration> {
        let mut delays = self.details.iter().filter_map(|d| d["retryDelay"].as_str());
        rate_limits::duration(delays.next()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(body: &str) -> Problem {
        Problem::read(body.as_bytes())
    }

    #[test]
    fn providers_describe_problems_in_many_ways() {
        let detailed = read(r#"{"error":{"message":"No such model","type":"x","code":"gone"}}"#);
        assert_eq!(
            (&*detailed.message, &*detailed.code),
            ("No such model", "gone")
        );
        let named = read(r#"{"error":{"message":"No","type":"rate_limit_error","code":null}}"#);
        assert_eq!(named.code, "rate_limit_error");
        let empty = read(r#"{"error":{"message":null,"code":null}}"#);
        assert_eq!(empty, Problem::default());
        assert_eq!(read(r#"{"error":"loading"}"#).message, "loading");
        assert_eq!(
            read("No models are available").message,
            "No models are available"
        );
        let bare =
            r#"{"object":"error","message":"Invalid model","type":"invalid_model","code":"1500"}"#;
        assert_eq!(read(bare).message, "Invalid model");
        let list = r#"{"detail":[{"loc":["body"],"msg":"Field required","type":"missing"}]}"#;
        assert_eq!(read(list).message, "Field required");
        let raw = r#"{"error":{"code":429,"message":"Provider returned error","metadata":{"raw":"{\"error\":{\"message\":\"Slow down\"}}"}}}"#;
        let behind = read(raw);
        assert_eq!((&*behind.message, &*behind.code), ("Slow down", "429"));
        let plan = r#"{"error":{"message":"Not here","param":"reasoning.summary","code":"subscription_sharing_unsupported_capability"}}"#;
        assert_eq!(read(plan).message, "Not here (reasoning.summary)");
        for unreadable in ["<html>Oops</html>", "{\"detail\":1}", ""] {
            assert_eq!(read(unreadable), Problem::default());
        }
    }

    #[test]
    fn a_list_of_problems_is_read_too() {
        let body = r#"[{"error":{"code":429,"message":"Too much","status":"RESOURCE_EXHAUSTED","details":[
            {"@type":"type.googleapis.com/google.rpc.Help"},
            {"@type":"type.googleapis.com/google.rpc.RetryInfo","retryDelay":"36s"}
        ]}}]"#;
        let problem = read(body);
        assert_eq!(problem.message, "Too much");
        assert_eq!(problem.code, "RESOURCE_EXHAUSTED");
        assert_eq!(problem.wait(), Some(Duration::from_secs(36)));
    }

    #[test]
    fn the_reason_hides_in_the_details() {
        let key = r#"{"error":{"code":400,"status":"INVALID_ARGUMENT","details":[
            {"reason":"API_KEY_INVALID","domain":"googleapis.com"}]}}"#;
        assert_eq!(read(key).code, "API_KEY_INVALID");
        let day = r#"{"error":{"code":429,"details":[{"violations":[
            {"quotaId":"GenerateRequestsPerDayPerProjectPerModel-FreeTier"}]}]}}"#;
        assert_eq!(read(day).code, "quota_exceeded");
    }
}
