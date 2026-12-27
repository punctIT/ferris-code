mod plan;
pub(super) mod problem;

use std::ops::RangeInclusive;
use std::time::Duration;

const LONGEST: usize = 300;
const NOT_THE_KEY: [&str; 2] = ["unsupported_country_region_territory", "403"];
const USED_UP_TODAY: &str = "free-models-per-day";
const NOT_VERIFIED: &str = "must be verified";
const WINDOW: [&str; 3] = ["context length", "context size", "context window"];
const LIKELY_WINDOW: RangeInclusive<u32> = 1000..=10_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Unreachable,
    Cut,
    KeyRejected,
    TooLarge { most: Option<u32> },
    LimitReached { wait: Option<Duration> },
    Busy,
    BadCall,
    Declined,
    NoTools,
    SignInNeeded,
    PlanUsedUp,
    Refused(String),
}

impl Failure {
    pub(super) fn of(status: u16, wait: Option<Duration>, message: &str, code: &str) -> Self {
        if let Some(failure) = plan::failure(code) {
            return failure;
        }
        match status {
            403 if NOT_THE_KEY.contains(&code) => Self::refused(status, message),
            403 if message.contains(NOT_VERIFIED) => Self::refused(status, message),
            401 | 403 => Self::KeyRejected,
            400 if is_about_the_key(message, code) => Self::KeyRejected,
            413 => Self::TooLarge { most: None },
            400 if is_too_long(message, code) => Self::too_large(message),
            400 if code == "tool_use_failed" => Self::BadCall,
            400 | 404 if is_about_tools(message) => Self::NoTools,
            429 if is_used_up(code) || message.contains(USED_UP_TODAY) => {
                Self::refused(status, message)
            }
            429 => Self::LimitReached { wait },
            503 if message.contains("No models are available") => {
                Self::Refused("No model is running there. Start one first.".into())
            }
            498 | 500..=599 => Self::Busy,
            _ => Self::refused(status, message),
        }
    }

    pub(super) fn refused(status: u16, message: &str) -> Self {
        let message = shorten(message);
        Self::Refused(if message.is_empty() {
            format!("The provider answered with error {status}.")
        } else {
            message
        })
    }

    pub(super) fn too_large(message: &str) -> Self {
        Self::TooLarge {
            most: window_in(message),
        }
    }

    pub(super) fn not_a_provider() -> Self {
        Self::Refused("This address doesn't answer like a model provider.".into())
    }

    pub(super) fn midway(message: &str, code: &str) -> Self {
        if let Some(failure) = plan::failure(code) {
            return failure;
        }
        match code {
            "tool_use_failed" => Self::BadCall,
            "rate_limit_exceeded" | "429" => Self::LimitReached { wait: None },
            "server_error" | "server_is_overloaded" | "500" | "502" | "503" | "504" => Self::Busy,
            _ if is_too_long(message, code) => Self::too_large(message),
            _ if message.trim().is_empty() => Self::Cut,
            _ => Self::Refused(shorten(message)),
        }
    }
}

fn is_about_the_key(message: &str, code: &str) -> bool {
    code == "API_KEY_INVALID" || message.to_lowercase().contains("valid api key")
}

fn is_too_long(message: &str, code: &str) -> bool {
    let known = matches!(
        code,
        "context_length_exceeded" | "exceed_context_size_error"
    );
    known || message.contains("input token count") || {
        let message = message.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|words| message.contains(words));
        has(&WINDOW) && has(&["maximum", "exceed", "too long", "too large"])
    }
}

fn window_in(message: &str) -> Option<u32> {
    let message = message.to_lowercase();
    let named = WINDOW.iter().filter_map(|words| {
        let (_, rest) = message.split_once(words)?;
        let rest = &rest[rest.find(|c: char| c.is_ascii_digit())?..];
        let number = rest.chars().take_while(|c| c.is_ascii_digit() || *c == ',');
        let number: String = number.filter(char::is_ascii_digit).collect();
        number.parse().ok()
    });
    let mut likely = named.filter(|tokens| LIKELY_WINDOW.contains(tokens));
    likely.next()
}

fn is_about_tools(message: &str) -> bool {
    let message = message.to_lowercase();
    let names_them = ["tool calling", "tool use", "support tools"]
        .iter()
        .any(|words| message.contains(words));
    let refuses = ["not support", "no endpoints found"]
        .iter()
        .any(|words| message.contains(words));
    names_them && refuses
}

fn is_used_up(code: &str) -> bool {
    let known = [
        "insufficient_quota",
        "credit_balance_exhausted",
        "quota_exceeded",
    ];
    known.contains(&code)
        || code.ends_with("_spend_limit_exceeded")
        || code.ends_with("_usage_limit_exceeded")
}

fn shorten(message: &str) -> String {
    let message = message.trim().lines().next().unwrap_or_default().trim_end();
    match message.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", message[..end].trim_end()),
        None => message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(status: u16, message: &str, code: &str) -> Failure {
        Failure::of(status, Some(Duration::from_secs(3)), message, code)
    }

    #[test]
    fn errors_are_told_apart() {
        let wait = Some(Duration::from_secs(3));
        assert_eq!(of(401, "", ""), Failure::KeyRejected);
        let unverified = of(403, "Your organization must be verified", "");
        assert!(matches!(unverified, Failure::Refused(_)));
        let too_large = Failure::TooLarge { most: None };
        assert_eq!(of(413, "", ""), too_large);
        assert_eq!(of(429, "", ""), Failure::LimitReached { wait });
        assert_eq!(of(503, "", ""), Failure::Busy);
        let idle = of(503, "No models are available", "");
        assert!(matches!(idle, Failure::Refused(_)));
        let small = of(400, "Too long", "exceed_context_size_error");
        assert_eq!(small, too_large);
        let long = of(400, "Too long", "context_length_exceeded");
        assert_eq!(long, too_large);
        assert_eq!(of(400, "", "tool_use_failed"), Failure::BadCall);
        let counted = "The input token count (2000000) exceeds the maximum";
        assert_eq!(of(400, counted, "INVALID_ARGUMENT"), too_large);
        let wrong = "Please pass a valid API key.";
        assert_eq!(of(400, wrong, "INVALID_ARGUMENT"), Failure::KeyRejected);
        for code in [
            "insufficient_quota",
            "quota_exceeded",
            "project_spend_limit_exceeded",
        ] {
            let broke = of(429, "No credit\n* more", code);
            assert_eq!(broke, Failure::Refused("No credit".into()));
        }
        let flagged = of(403, "Your input was flagged", "403");
        assert!(matches!(flagged, Failure::Refused(_)));
        let today = of(429, "Rate limit exceeded: free-models-per-day", "429");
        assert!(matches!(today, Failure::Refused(_)));
        assert_eq!(Failure::midway("Overloaded", "502"), Failure::Busy);
        let place = of(403, "Not here", "unsupported_country_region_territory");
        assert_eq!(place, Failure::Refused("Not here".into()));
    }

    #[test]
    fn a_model_that_says_how_much_it_reads_is_believed() {
        let vllm = "This model's maximum context length is 32768 tokens. However, your request has 40210 input tokens.";
        let most = Some(32_768);
        assert_eq!(of(400, vllm, "400"), Failure::TooLarge { most });
        let llama =
            "the request exceeds the available context size (8,192 tokens), try increasing it";
        let most = Some(8192);
        assert_eq!(of(400, llama, ""), Failure::TooLarge { most });
        let other = of(400, "Unknown field context window", "");
        assert!(matches!(other, Failure::Refused(_)));
    }

    #[test]
    fn models_without_tools_are_told_apart() {
        for (status, message) in [
            (400, "`tool calling` is not supported with this model"),
            (
                400,
                "registry.ollama.ai/library/phi:latest does not support tools",
            ),
            (404, "No endpoints found that support tool use."),
        ] {
            assert_eq!(of(status, message, ""), Failure::NoTools, "{message}");
        }
        let other = of(400, "`tool_choice` has to be auto", "");
        assert!(matches!(other, Failure::Refused(_)));
    }

    #[test]
    fn the_provider_explains_other_errors() {
        let gone = of(404, " No such model ", "");
        assert_eq!(gone, Failure::Refused("No such model".into()));
        let silent = Failure::Refused("The provider answered with error 404.".into());
        assert_eq!(of(404, "", ""), silent);
        let Failure::Refused(text) = of(404, &"ț".repeat(9000), "") else {
            panic!("it is a refusal");
        };
        assert_eq!(text.chars().count(), LONGEST + 1);
    }
}
