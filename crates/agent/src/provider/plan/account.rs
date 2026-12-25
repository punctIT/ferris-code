use serde::{Deserialize, Serialize};

use crate::provider::Key;
use crate::sign_in::now;
use crate::sign_in::token_answers::Granted;

const SOON: u64 = 60;
const USUAL_LIFE: u64 = 60 * 60;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub who: Option<Who>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<Pass>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Who {
    pub sub: String,
    pub email: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pass {
    access: String,
    pub refresh: Option<String>,
    until: u64,
}

impl Account {
    pub fn read(written: &str) -> Option<Self> {
        serde_json::from_str(written).ok()
    }

    pub fn written(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn host(&mut self) -> String {
        self.host.get_or_insert_with(new_host).clone()
    }
}

impl Pass {
    pub fn new(granted: Granted, before: Option<&Self>) -> Self {
        let refresh = granted.refresh_token.clone();
        Self {
            until: now() + granted.seconds().unwrap_or(USUAL_LIFE),
            access: granted.access_token,
            refresh: refresh.or_else(|| before?.refresh.clone()),
        }
    }

    pub fn token(&self) -> Key {
        Key::new(&self.access)
    }

    pub fn ends_soon(&self) -> bool {
        self.until <= now() + SOON
    }

    pub fn is_over(&self) -> bool {
        self.until <= now()
    }
}

fn new_host() -> String {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).expect("the system gives random numbers");
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let digits = format!("{:032x}", u128::from_be_bytes(bytes));
    let parts = [0..8, 8..12, 12..16, 16..20, 20..32].map(|part| &digits[part]);
    format!("urn:uuid:{}", parts.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_computer_gets_a_name_of_its_own_and_keeps_it() {
        let mut account = Account::default();
        let host = account.host();
        assert_eq!(account.host(), host);
        assert_ne!(Account::default().host(), host);
        let digits = host.strip_prefix("urn:uuid:").unwrap();
        let lengths: Vec<_> = digits.split('-').map(str::len).collect();
        assert_eq!(lengths, [8, 4, 4, 4, 12]);
        assert_eq!(&digits[14..15], "4");
        assert!(["8", "9", "a", "b"].contains(&&digits[19..20]));
        let read = Account::read(&account.written()).unwrap();
        assert_eq!(read.host.as_deref(), Some(&*host));
        assert!(read.pass.is_none() && read.client.is_none());
    }
}
