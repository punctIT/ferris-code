#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod edge;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
mod place;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod scripts;
mod stage;
#[cfg(target_os = "linux")]
mod webkit;

use std::path::Path;

use common::PageSeen;
use serde::{Deserialize, Serialize};

#[cfg(target_os = "windows")]
pub use edge::Browser;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::Browser;
pub use place::{Area, Place};
pub use stage::{GUEST, HOST};
#[cfg(target_os = "linux")]
pub use webkit::{Browser, ROLE, helper};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Site(String),
    Stage(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum News {
    Address(String),
    Title(String),
    Busy(bool),
    Moves { back: bool, forward: bool },
    WholeWindow(bool),
    DownloadRefused,
    Seen(Option<PageSeen>),
    Acted(Result<(), String>),
    Broken(Trouble),
    Said(String),
    Escaped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trouble {
    NoEngine,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Back,
    Forward,
    Reload,
    Stop,
}

pub struct Start<'a> {
    pub content: Content,
    pub folder: &'a Path,
    pub place: Place,
    pub light: bool,
    pub wake: Box<dyn Fn() + Send>,
}

pub fn may_open(address: &str) -> bool {
    let start = address.get(..8).unwrap_or(address).to_ascii_lowercase();
    start.starts_with("http://") || start == "https://" || address == "about:blank"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_addresses_open() {
        for address in [
            "https://example.com",
            "HTTP://localhost:3000",
            "about:blank",
        ] {
            assert!(may_open(address), "{address}");
        }
        for address in [
            "file:///C:/Windows/win.ini",
            "javascript:alert(1)",
            "data:text/html,hi",
            "ms-settings:privacy",
            "about:config",
            "https:/",
            "",
            "ășțîâ",
        ] {
            assert!(!may_open(address), "{address}");
        }
    }
}
