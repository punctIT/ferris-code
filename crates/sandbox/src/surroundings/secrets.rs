const TELLING: [&str; 17] = [
    "APIKEY",
    "AUTH",
    "CONNECTIONSTRING",
    "CONNSTR",
    "COOKIE",
    "CREDENTIAL",
    "CREDENTIALS",
    "DSN",
    "KEY",
    "PASS",
    "PASSPHRASE",
    "PASSWD",
    "PASSWORD",
    "PAT",
    "SECRET",
    "TOKEN",
    "WEBHOOK",
];
const TELLING_AT_THE_END: &str = "PWD";
const LEADS_TO_KEYS: &str = "SSH_AGENT_PID";
const OF_THE_NETWORK: &str = "PROXY";

const BEGINNINGS: [&str; 24] = [
    "-----BEGIN ",
    "AIza",
    "AKIA",
    "ASIA",
    "SG.",
    "dckr_pat_",
    "eyJ",
    "gho_",
    "ghp_",
    "ghr_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "glpat-",
    "gsk_",
    "hf_",
    "npm_",
    "pypi-",
    "rk_live_",
    "sk-",
    "sk_live_",
    "xapp-",
    "xoxb-",
    "xoxp-",
];
const SHORTEST: usize = 20;

pub fn is_one(name: &str, value: &str, online: bool) -> bool {
    let name = name.to_uppercase();
    let is_needed = online && name.ends_with(OF_THE_NETWORK);
    is_named_like_one(&name) || looks_like_one(value) || (!is_needed && opens_a_door(value))
}

fn is_named_like_one(name: &str) -> bool {
    let mut parts = name.split(['_', '-', '.']);
    let ends_like_one = name
        .rsplit_once(['_', '-', '.'])
        .is_some_and(|(_, end)| end == TELLING_AT_THE_END);
    name == LEADS_TO_KEYS || ends_like_one || parts.any(|part| TELLING.contains(&part))
}

fn looks_like_one(value: &str) -> bool {
    let value = value.trim();
    value.len() >= SHORTEST && BEGINNINGS.iter().any(|begins| value.starts_with(begins))
}

fn opens_a_door(value: &str) -> bool {
    value.split("://").skip(1).any(|address| {
        let whole = address.split(['/', '?', '#', ' ']).next();
        let user = whole.and_then(|whole| whole.rsplit_once('@'));
        user.is_some_and(|(user, _)| {
            user.split_once(':')
                .is_some_and(|(_, word)| !word.is_empty())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_with_secrets_are_known_by_their_names() {
        for name in [
            "OPENAI_API_KEY",
            "GITHUB_TOKEN",
            "AWS_ACCESS_KEY_ID",
            "aws_secret_access_key",
            "DB_PASSWORD",
            "DB_PWD",
            "SENTRY_DSN",
            "SLACK_WEBHOOK",
            "AZURE_DEVOPS_EXT_PAT",
            "SSH_AUTH_SOCK",
        ] {
            assert!(is_one(name, "x", true), "{name}");
        }
        for name in [
            "PATH",
            "PATHEXT",
            "HOME",
            "GIT_AUTHOR_NAME",
            "TOKENIZERS_PARALLELISM",
            "KEYBOARD_LAYOUT",
            "PWD",
            "OLDPWD",
            "PASSENGER_COUNT",
        ] {
            assert!(!is_one(name, "/usr/bin:/bin", false), "{name}");
        }
    }

    #[test]
    fn variables_with_secrets_are_known_by_what_they_hold() {
        let long = "x".repeat(SHORTEST);
        for value in [
            format!("sk-{long}"),
            format!("ghp_{long}"),
            "postgres://me:word@db.example.com/shop".into(),
            "https://me:word@example.com".into(),
        ] {
            assert!(is_one("SETTING", &value, true), "{value}");
        }
        for value in [
            "https://example.com/a:b@c",
            "https://me@example.com",
            "sk-short",
            "C:\\Program Files;C:\\Windows",
            "http://localhost:3000",
        ] {
            assert!(!is_one("SETTING", value, false), "{value}");
        }
        let way_out = "http://me:word@proxy.example.com:8080";
        assert!(is_one("HTTPS_PROXY", way_out, false));
        assert!(!is_one("https_proxy", way_out, true));
    }
}
