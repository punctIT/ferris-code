#[cfg(windows)]
#[allow(unsafe_code)]
mod edge;
#[cfg(not(windows))]
mod missing;

use std::path::Path;

use common::PageSeen;

#[cfg(windows)]
pub use edge::Browser;
#[cfg(not(windows))]
pub use missing::Browser;

pub const HOST: &str = concat!(
    include_str!("stage/board.html"),
    "<style>",
    include_str!("stage/board.css"),
    "</style><script>",
    include_str!("stage/board/view.js"),
    include_str!("stage/board/pages.js"),
    include_str!("stage/board/parts.js"),
    include_str!("stage/board/hands.js"),
    include_str!("stage/wire.js"),
    "</script>",
);
pub const GUEST: &str = include_str!("stage/guest.js");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Site(String),
    Stage(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    NoEngine,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Back,
    Forward,
    Reload,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub area: Area,
    pub covered: Vec<Area>,
    pub rounding: i32,
}

pub struct Start<'a> {
    pub content: Content,
    pub folder: &'a Path,
    pub place: Place,
    pub light: bool,
    pub wake: Box<dyn Fn()>,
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
