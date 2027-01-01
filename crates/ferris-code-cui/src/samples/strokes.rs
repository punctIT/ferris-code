use appcui::input::KeyCode;

use crate::platform::keys::Stroke;

pub fn letters(text: &str) -> impl Iterator<Item = Stroke> + '_ {
    text.chars().map(|letter| Stroke {
        letter: Some(letter),
        ..press(KeyCode::None)
    })
}

pub fn press(code: KeyCode) -> Stroke {
    Stroke {
        code,
        letter: None,
        shift: false,
        ctrl: false,
        alt: false,
    }
}

pub fn with_ctrl(code: KeyCode) -> Stroke {
    Stroke {
        ctrl: true,
        ..press(code)
    }
}

pub fn with_shift(code: KeyCode) -> Stroke {
    Stroke {
        shift: true,
        ..press(code)
    }
}
