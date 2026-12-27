use std::fmt;
use std::net::IpAddr;

use reqwest::Url;

use crate::provider::Failure;

const HERE: [&str; 4] = ["localhost", "127.0.0.1", "[::1]", "::1"];

#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    pub fn new(key: &str) -> Self {
        Self(key.trim().to_owned())
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(…)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    ChatCompletions,
    Groq,
    Responses,
    ChatGpt,
    Claude,
    Gemini,
    Mistral,
    DeepSeek,
    OpenRouter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub api: Api,
    pub base_url: String,
    pub key: Option<Key>,
    pub own_network: bool,
}

impl Endpoint {
    pub(in crate::provider) fn address(&self) -> &str {
        self.base_url.trim().trim_end_matches('/')
    }

    pub(in crate::provider) fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.address())
    }

    fn is_safe(&self) -> bool {
        is_safe(self.address(), self.key.is_some(), self.own_network)
    }

    pub fn is_at_home(&self) -> bool {
        let url = Url::parse(self.address()).ok();
        let host = url.as_ref().and_then(Url::host_str);
        self.own_network && host.is_some_and(|host| HERE.contains(&host) || is_near(host))
    }

    pub fn check(&self) -> Result<(), Failure> {
        if self.is_safe() {
            Ok(())
        } else {
            let why = "The address has to start with https://";
            Err(Failure::Refused(why.into()))
        }
    }
}

pub(crate) fn is_safe(address: &str, with_key: bool, own_network: bool) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    let here = url.host_str().is_some_and(|host| HERE.contains(&host));
    match url.scheme() {
        "https" => true,
        "http" => {
            let near = own_network && url.host_str().is_some_and(is_near);
            here || near || !with_key
        }
        _ => false,
    }
}

pub fn is_near(host: &str) -> bool {
    let address = host.trim_start_matches('[').trim_end_matches(']');
    match address.parse() {
        Ok(IpAddr::V4(address)) => address.is_private() || address.is_link_local(),
        Ok(IpAddr::V6(address)) => address.is_unique_local() || address.is_unicast_link_local(),
        Err(_) => {
            let inside = [".local", ".lan", ".home", ".internal", ".home.arpa"];
            !host.contains('.') || inside.iter().any(|end| host.ends_with(end))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoint(url: &str, key: Option<&str>) -> Endpoint {
        Endpoint {
            api: Api::ChatCompletions,
            base_url: url.into(),
            key: key.map(Key::new),
            own_network: false,
        }
    }

    #[test]
    fn a_key_only_travels_encrypted() {
        assert!(endpoint("https://api.example.com/v1", Some("k")).is_safe());
        assert!(endpoint("http://localhost:11434/v1", Some("k")).is_safe());
        assert!(endpoint("http://192.168.1.4:8000/v1", None).is_safe());
        assert!(!endpoint("http://api.example.com/v1", Some("k")).is_safe());
        assert!(!endpoint("http://localhost.example.com", Some("k")).is_safe());
        assert!(!endpoint("ftp://localhost", None).is_safe());
        assert!(!endpoint("api.example.com", None).is_safe());
    }

    #[test]
    fn a_key_may_stay_inside_your_own_network() {
        let safe = |url: &str| {
            let own = Endpoint {
                own_network: true,
                ..endpoint(url, Some("k"))
            };
            assert!(!endpoint(url, Some("k")).is_safe());
            own.is_safe()
        };
        for near in [
            "192.168.1.20",
            "10.0.0.7",
            "172.20.0.3",
            "studio",
            "studio.local",
            "[fd00::1]",
        ] {
            assert!(safe(&format!("http://{near}:1337/v1")), "{near}");
        }
        for far in ["8.8.8.8", "172.40.0.3", "ai.example.com", "[2001:4860::1]"] {
            assert!(!safe(&format!("http://{far}:1337/v1")), "{far}");
        }
    }

    #[test]
    fn a_provider_of_your_own_may_still_be_far_away() {
        let at_home = |url: &str| {
            let own = Endpoint {
                own_network: true,
                ..endpoint(url, None)
            };
            assert!(!endpoint(url, None).is_at_home());
            own.is_at_home()
        };
        for near in ["localhost", "127.0.0.1", "[::1]", "192.168.1.20", "studio"] {
            assert!(at_home(&format!("http://{near}:1337/v1")), "{near}");
        }
        assert!(!at_home("https://ai.example.com/v1") && !at_home("not an address"));
    }

    #[test]
    fn a_key_never_shows_up_in_debug_output() {
        let shown = format!("{:?}", endpoint("https://a.example", Some("gsk_secret")));
        assert!(!shown.contains("secret"));
    }

    #[test]
    fn addresses_are_joined_with_one_slash() {
        for base in ["https://a.example/v1", " https://a.example/v1/ "] {
            assert_eq!(
                endpoint(base, None).url("models"),
                "https://a.example/v1/models"
            );
        }
    }
}
