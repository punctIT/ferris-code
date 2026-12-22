use std::time::Duration;

const LONGEST: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Unreachable,
    Cut,
    KeyRejected,
    TooLarge,
    LimitReached { wait: Option<Duration> },
    Busy,
    BadCall,
    Declined,
    Refused(String),
}

impl Failure {
    pub(super) fn of(status: u16, wait: Option<Duration>, message: &str, code: &str) -> Self {
        match status {
            403 if code == "unsupported_country_region_territory" => Self::refused(status, message),
            401 | 403 => Self::KeyRejected,
            400 if is_about_the_key(message, code) => Self::KeyRejected,
            413 => Self::TooLarge,
            400 if is_too_long(message, code) => Self::TooLarge,
            400 if code == "tool_use_failed" => Self::BadCall,
            429 if is_used_up(code) => Self::refused(status, message),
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

    pub(super) fn not_a_provider() -> Self {
        Self::Refused("This address doesn't answer like a model provider.".into())
    }

    pub(super) fn midway(message: &str, code: &str) -> Self {
        match code {
            "tool_use_failed" => Self::BadCall,
            "rate_limit_exceeded" => Self::LimitReached { wait: None },
            "server_error" | "server_is_overloaded" => Self::Busy,
            _ if is_too_long(message, code) => Self::TooLarge,
            _ if message.trim().is_empty() => Self::Cut,
            _ => Self::Refused(shorten(message)),
        }
    }
}

fn is_about_the_key(message: &str, code: &str) -> bool {
    code == "API_KEY_INVALID" || message.to_lowercase().contains("valid api key")
}

fn is_too_long(message: &str, code: &str) -> bool {
    matches!(
        code,
        "context_length_exceeded" | "exceed_context_size_error"
    ) || message.contains("input token count")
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
        assert_eq!(of(413, "", ""), Failure::TooLarge);
        assert_eq!(of(429, "", ""), Failure::LimitReached { wait });
        assert_eq!(of(503, "", ""), Failure::Busy);
        let idle = of(503, "No models are available", "");
        assert!(matches!(idle, Failure::Refused(_)));
        let small = of(400, "Too long", "exceed_context_size_error");
        assert_eq!(small, Failure::TooLarge);
        let long = of(400, "Too long", "context_length_exceeded");
        assert_eq!(long, Failure::TooLarge);
        assert_eq!(of(400, "", "tool_use_failed"), Failure::BadCall);
        let counted = "The input token count (2000000) exceeds the maximum";
        assert_eq!(of(400, counted, "INVALID_ARGUMENT"), Failure::TooLarge);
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
        let place = of(403, "Not here", "unsupported_country_region_territory");
        assert_eq!(place, Failure::Refused("Not here".into()));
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
