use appcui::input::KeyCode;

use crate::platform::keys::Stroke;
use crate::text::{Buffer, Step};

impl Step {
    pub fn of(key: Stroke) -> Option<Self> {
        match key.code {
            KeyCode::Left if key.ctrl => Some(Self::WordLeft),
            KeyCode::Right if key.ctrl => Some(Self::WordRight),
            KeyCode::Left => Some(Self::Left),
            KeyCode::Right => Some(Self::Right),
            KeyCode::Home if !key.ctrl => Some(Self::LineStart),
            KeyCode::End if !key.ctrl => Some(Self::LineEnd),
            KeyCode::Up if !key.ctrl => Some(Self::Up),
            KeyCode::Down if !key.ctrl => Some(Self::Down),
            _ => None,
        }
    }
}

impl Buffer {
    pub fn key(&mut self, key: Stroke) -> bool {
        let is_ctrl = key.ctrl && !key.alt;
        match key.code {
            KeyCode::Backspace if key.ctrl || key.alt => self.erase(Step::WordLeft),
            KeyCode::Backspace => self.erase(Step::Left),
            KeyCode::Delete if key.ctrl => self.erase(Step::WordRight),
            KeyCode::Delete => self.erase(Step::Right),
            KeyCode::A if is_ctrl => self.select_all(),
            KeyCode::Z if is_ctrl => self.undo(),
            KeyCode::W if is_ctrl => self.erase(Step::WordLeft),
            KeyCode::U if is_ctrl => self.erase(Step::LineStart),
            _ => match key.letter {
                Some(letter) => self.write(letter.encode_utf8(&mut [0; 4])),
                None => return false,
            },
        }
        true
    }
}
