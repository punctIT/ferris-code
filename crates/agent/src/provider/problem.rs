use std::time::Duration;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::provider::limits;

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Problem {
    pub message: String,
    pub code: String,
    details: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Refusal {
    One { error: Problem },
    Many(Vec<Refusal>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Detailed {
        #[serde(default)]
        message: Option<String>,
        code: Option<Value>,
        #[serde(rename = "type")]
        kind: Option<String>,
        status: Option<String>,
        #[serde(default)]
        details: Option<Vec<Value>>,
    },
    Text(String),
}

impl<'de> Deserialize<'de> for Problem {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(match Written::deserialize(from)? {
            Written::Detailed {
                message,
                code,
                kind,
                status,
                details,
            } => {
                let details = details.unwrap_or_default();
                let code = code.as_ref().and_then(Value::as_str).map(str::to_owned);
                let code = reason(&details).or(code).or(status).or(kind);
                Self {
                    message: message.unwrap_or_default(),
                    code: code.unwrap_or_default(),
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
        }
    }
}

impl Problem {
    pub(super) fn read(body: &[u8]) -> Self {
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

    pub(super) fn wait(&self) -> Option<Duration> {
        let mut delays = self.details.iter().filter_map(|d| d["retryDelay"].as_str());
        limits::duration(delays.next()?)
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
