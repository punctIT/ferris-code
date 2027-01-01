use std::env;
use std::io::{Write, stdout};

use appcui::system::Clipboard;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

const MOST_THROUGH_THE_TERMINAL: usize = 72 * 1024;

pub fn copy(text: &str) -> bool {
    if has_a_desktop() {
        Clipboard::set_text(text);
        return true;
    }
    through_the_terminal(text)
}

pub fn paste() -> Option<String> {
    has_a_desktop().then(Clipboard::text)?
}

fn has_a_desktop() -> bool {
    let is_set = |name: &str| env::var_os(name).is_some_and(|value| !value.is_empty());
    is_set("DISPLAY") || is_set("WAYLAND_DISPLAY")
}

fn through_the_terminal(text: &str) -> bool {
    if text.len() > MOST_THROUGH_THE_TERMINAL {
        return false;
    }
    let text = BASE64_STANDARD.encode(text);
    let mut out = stdout().lock();
    let written = write!(out, "\x1b]52;c;{text}\x07");
    written.and_then(|()| out.flush()).is_ok()
}
