const TELLING: [&str; 11] = [
    "APIKEY",
    "CREDENTIAL",
    "CREDENTIALS",
    "KEY",
    "PASS",
    "PASSPHRASE",
    "PASSWD",
    "PASSWORD",
    "PAT",
    "SECRET",
    "TOKEN",
];
const LEADS_TO_KEYS: [&str; 2] = ["SSH_AGENT_PID", "SSH_AUTH_SOCK"];

pub fn is_named_like_one(variable: &str) -> bool {
    let name = variable.to_uppercase();
    LEADS_TO_KEYS.contains(&name.as_str())
        || name
            .split(['_', '-', '.'])
            .any(|part| TELLING.contains(&part))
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
            "AZURE_DEVOPS_EXT_PAT",
            "SSH_AUTH_SOCK",
        ] {
            assert!(is_named_like_one(name), "{name}");
        }
        for name in [
            "PATH",
            "PATHEXT",
            "HOME",
            "GIT_AUTHOR_NAME",
            "TOKENIZERS_PARALLELISM",
            "KEYBOARD_LAYOUT",
            "PWD",
            "PASSENGER_COUNT",
        ] {
            assert!(!is_named_like_one(name), "{name}");
        }
    }
}
