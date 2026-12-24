use std::net::IpAddr;

use url::{Host, Url};

use crate::platform::web::{News, Trouble};

const SEARCH: &str = "https://duckduckgo.com/";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Site {
    pub address: String,
    pub title: String,
    pub typed: String,
    pub choose_typed: bool,
    pub busy: bool,
    pub back: bool,
    pub forward: bool,
    pub whole_window: bool,
    pub refused_download: bool,
    pub trouble: Option<Trouble>,
}

impl Site {
    pub fn go_to(&mut self, address: String) {
        *self = Self {
            busy: true,
            typed: address.clone(),
            address,
            back: self.back,
            forward: self.forward,
            ..Self::default()
        };
    }

    pub fn hear(&mut self, news: News) {
        match news {
            News::Address(address) => {
                self.typed.clone_from(&address);
                self.address = address;
            }
            News::Title(title) => self.title = title,
            News::Busy(busy) => {
                self.busy = busy;
                self.refused_download &= !busy;
            }
            News::Moves { back, forward } => (self.back, self.forward) = (back, forward),
            News::WholeWindow(whole) => self.whole_window = whole,
            News::DownloadRefused => self.refused_download = true,
            News::Seen(_) | News::Acted(_) | News::Said(_) | News::Escaped => {}
            News::Broken(trouble) => {
                self.trouble = Some(trouble);
                self.rests();
            }
        }
    }

    pub fn rests(&mut self) {
        self.busy = false;
        self.back = false;
        self.forward = false;
        self.whole_window = false;
    }

    pub fn name(&self) -> String {
        if self.title.is_empty() {
            host_of(&self.address).unwrap_or_else(|| "Web page".into())
        } else {
            self.title.clone()
        }
    }
}

pub fn host_of(address: &str) -> Option<String> {
    let url = web(address)?;
    let host = url.host_str()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

fn web(address: &str) -> Option<Url> {
    let url = Url::parse(address).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.has_host()).then_some(url)
}

pub fn is_web(address: &str) -> bool {
    web(address).is_some()
}

pub fn address_of(typed: &str) -> Option<String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    if let Some(url) = web(typed) {
        return Some(url.into());
    }
    let looks_whole = !typed.contains(char::is_whitespace) && !typed.contains("://");
    let short = looks_whole
        .then(|| web(&format!("https://{typed}")))
        .flatten()
        .filter(|url| url.username().is_empty());
    if let Some(mut url) = short {
        let is_near = is_nearby(&url);
        if is_near {
            url.set_scheme("http").ok()?;
        }
        let has_ending = url.host_str().is_some_and(|host| host.contains('.'));
        if is_near || has_ending {
            return Some(url.into());
        }
    }
    let mut search = Url::parse(SEARCH).ok()?;
    search.query_pairs_mut().append_pair("q", typed);
    Some(search.into())
}

fn is_nearby(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(name)) => {
            name == "localhost"
                || [".localhost", ".local", ".test"]
                    .iter()
                    .any(|end| name.ends_with(end))
        }
        Some(Host::Ipv4(ip)) => is_private(ip.into()),
        Some(Host::Ipv6(ip)) => is_private(ip.into()),
        None => false,
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_unspecified(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unspecified(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_becomes_an_address() {
        for (typed, address) in [
            ("youtube.com", "https://youtube.com/"),
            (" https://a.com/b?c=d#e ", "https://a.com/b?c=d#e"),
            ("http://a.com", "http://a.com/"),
            ("docs.rs/egui", "https://docs.rs/egui"),
            ("localhost:3000/a", "http://localhost:3000/a"),
            ("127.0.0.1:8080", "http://127.0.0.1:8080/"),
            ("192.168.1.4", "http://192.168.1.4/"),
            ("app.test", "http://app.test/"),
            ("8.8.8.8", "https://8.8.8.8/"),
        ] {
            assert_eq!(address_of(typed).as_deref(), Some(address), "{typed}");
        }
        assert_eq!(address_of("  "), None);
    }

    #[test]
    fn anything_else_is_searched_for() {
        for (typed, query) in [
            ("how do lifetimes work?", "how+do+lifetimes+work%3F"),
            ("egui", "egui"),
            ("javascript:alert(1)", "javascript%3Aalert%281%29"),
            ("file:///C:/Windows", "file%3A%2F%2F%2FC%3A%2FWindows"),
            ("me@example.com", "me%40example.com"),
        ] {
            let address = address_of(typed).unwrap();
            assert_eq!(address, format!("{SEARCH}?q={query}"), "{typed}");
        }
    }

    #[test]
    fn a_site_is_named_after_its_title_or_its_host() {
        let mut site = Site::default();
        assert_eq!(site.name(), "Web page");
        site.go_to("https://www.example.com:81/a".into());
        assert_eq!((site.name().as_str(), site.busy), ("example.com:81", true));
        site.hear(News::Title("An example".into()));
        assert_eq!(site.name(), "An example");
        site.go_to("http://localhost:3000/".into());
        assert_eq!(site.name(), "localhost:3000");
    }

    #[test]
    fn a_stopped_page_waits_for_nothing() {
        let mut site = Site::default();
        site.go_to("https://example.com/".into());
        site.hear(News::Moves {
            back: true,
            forward: true,
        });
        site.hear(News::WholeWindow(true));
        site.hear(News::Broken(Trouble::Stopped));
        assert_eq!(site.trouble, Some(Trouble::Stopped));
        assert!(!site.busy && !site.back && !site.forward && !site.whole_window);
        site.go_to("https://example.com/".into());
        assert_eq!(site.trouble, None);
    }

    #[test]
    fn the_word_about_a_download_leaves_with_the_next_page() {
        let mut site = Site::default();
        site.hear(News::Busy(true));
        site.hear(News::DownloadRefused);
        site.hear(News::Busy(false));
        assert!(site.refused_download);
        site.hear(News::Busy(true));
        assert!(!site.refused_download);
    }
}
