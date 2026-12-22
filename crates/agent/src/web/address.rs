use std::fmt::{self, Display, Formatter};

use reqwest::Url;

use crate::web::network;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address(Url);

impl Address {
    pub fn read(typed: &str) -> Result<Self, String> {
        let typed = typed.trim().trim_matches(['<', '>']);
        let wrong = || format!("{typed} is not the whole address of a web page.");
        if typed.starts_with('/') {
            return Err(wrong());
        }
        let url = if typed.contains("://") {
            Url::parse(typed)
        } else {
            Url::parse(&format!("https://{typed}"))
        };
        Self::of(url.map_err(|_| wrong())?).ok_or_else(wrong)
    }

    pub fn of(mut url: Url) -> Option<Self> {
        let is_web = matches!(url.scheme(), "http" | "https") && url.has_host();
        let has_secrets = !url.username().is_empty() || url.password().is_some();
        if !is_web || has_secrets {
            return None;
        }
        url.set_fragment(None);
        Some(Self(url))
    }

    pub fn url(&self) -> &Url {
        &self.0
    }

    pub(super) fn host(&self) -> &str {
        self.0.host_str().unwrap_or_default()
    }

    pub fn site(&self) -> String {
        let host = self.host();
        let host = host.strip_prefix("www.").unwrap_or(host);
        match self.0.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        }
    }

    pub fn short(&self) -> String {
        let whole = self.0.as_str();
        let short = whole.strip_prefix("https://").unwrap_or(whole);
        short.trim_end_matches('/').to_owned()
    }

    pub fn is_nearby(&self) -> bool {
        network::is_nearby(self.host())
    }

    pub(super) fn next(&self, place: &str) -> Option<Self> {
        Self::of(self.0.join(place).ok()?)
    }

    pub(super) fn leads_on_to(&self, next: &Self, is_allowed: impl Fn(&Self) -> bool) -> bool {
        let less_safe = self.0.scheme() == "https" && next.0.scheme() == "http";
        let comes_inside = next.is_nearby() && !self.is_nearby();
        !less_safe && !comes_inside && (self.site() == next.site() || is_allowed(next))
    }
}

impl Display for Address {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(typed: &str) -> Address {
        Address::read(typed).unwrap()
    }

    #[test]
    fn an_address_can_be_typed_short() {
        for typed in [
            "docs.python.org/3/",
            " <https://docs.python.org/3/#top> ",
            "HTTPS://docs.python.org:443/3/",
        ] {
            let read = address(typed);
            assert_eq!(read.to_string(), "https://docs.python.org/3/");
            assert_eq!(read.short(), "docs.python.org/3");
            assert_eq!(read.site(), "docs.python.org");
        }
        let local = address("http://localhost:3000/a?b=c");
        assert_eq!(local.site(), "localhost:3000");
        assert_eq!(local.short(), "http://localhost:3000/a?b=c");
        assert!(local.is_nearby() && !address("example.com").is_nearby());
    }

    #[test]
    fn only_web_pages_without_a_password_are_addresses() {
        for typed in [
            "",
            "file:///C:/Windows/win.ini",
            "ftp://example.com/a",
            "javascript:alert(1)",
            "https://me:secret@example.com/",
            "https://me@example.com/",
            "two words",
            "/guide/start",
            "https://",
        ] {
            assert!(Address::read(typed).is_err(), "{typed}");
        }
    }

    #[test]
    fn a_page_may_only_send_us_on_within_its_site() {
        let leads = |from: &str, to: &str, allowed: bool| {
            let from = address(from);
            from.leads_on_to(&from.next(to).unwrap(), |_| allowed)
        };
        assert!(leads(
            "http://example.com/a",
            "https://www.example.com/a",
            false
        ));
        assert!(leads("https://example.com/a/b", "../c", false));
        assert!(!leads("https://example.com/", "https://other.com/", false));
        assert!(leads("https://example.com/", "https://other.com/", true));
        assert!(!leads("https://example.com/", "http://example.com/", true));
        assert!(!leads("http://example.com/", "http://192.168.1.1/", true));
        assert!(!leads(
            "http://example.com/",
            "http://example.com:81/",
            false
        ));
    }
}
