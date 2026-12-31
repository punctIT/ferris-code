#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

use appcui::input::{Key, KeyCode, KeyModifier};

#[cfg(not(target_os = "windows"))]
use unix as system;
#[cfg(target_os = "windows")]
use windows as system;

#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    pub code: KeyCode,
    pub letter: Option<char>,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl Stroke {
    pub fn new(key: Key, character: char) -> Self {
        let held = |modifier| key.modifier.contains(modifier);
        Self {
            code: key.code,
            letter: system::letter(key, character),
            shift: held(KeyModifier::Shift),
            ctrl: held(KeyModifier::Ctrl),
            alt: held(KeyModifier::Alt) && character.is_ascii(),
        }
    }

    pub fn is_plain(&self) -> bool {
        !self.shift && !self.ctrl && !self.alt
    }

    pub fn is_ctrl(&self, code: KeyCode) -> bool {
        self.code == code && self.ctrl && !self.alt && !self.shift
    }
}
