use std::path::Path;

const NAMES: [&str; 18] = [
    ".env",
    ".envrc",
    ".git-credentials",
    ".htpasswd",
    ".netrc",
    "_netrc",
    ".npmrc",
    ".pgpass",
    ".pypirc",
    ".vault-token",
    "credentials",
    "credentials.json",
    "credentials.toml",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "id_rsa",
    "service-account.json",
];

const ENDINGS: [&str; 9] = [
    "jks", "kdbx", "key", "keystore", "p12", "pem", "pfx", "ppk", "tfstate",
];

const HARMLESS: [&str; 5] = ["dist", "example", "sample", "schema", "template"];

pub fn may_hold_secrets(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let name = name.to_string_lossy().to_lowercase();
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    if name.starts_with(".env.") {
        return !HARMLESS.contains(&ending);
    }
    let secrets = name.split('.').next() == Some("secrets") && !HARMLESS.contains(&ending);
    let code = matches!(ending, "rs" | "py" | "ts" | "js" | "go" | "java" | "cs");
    NAMES.contains(&name.as_str()) || ENDINGS.contains(&ending) || (secrets && !code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_recognised_by_their_names() {
        for name in [
            ".env",
            "app/.env.production",
            "ID_RSA",
            "certs/server.key",
            "secrets",
            "secrets.toml",
            ".cargo/credentials.toml",
        ] {
            assert!(may_hold_secrets(Path::new(name)), "{name}");
        }
        for name in [
            ".env.example",
            "src/main.rs",
            "src/secrets.rs",
            "keys.rs",
            "environment.md",
        ] {
            assert!(!may_hold_secrets(Path::new(name)), "{name}");
        }
    }
}
