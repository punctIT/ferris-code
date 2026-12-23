use std::path::Path;

use serde::{Deserialize, Serialize};

pub const PICTURE_ENDINGS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Picture {
    pub file: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
}

pub fn is_picture(path: &Path) -> bool {
    let ending = path.extension().and_then(|ending| ending.to_str());
    ending.is_some_and(|ending| {
        PICTURE_ENDINGS
            .iter()
            .any(|known| ending.eq_ignore_ascii_case(known))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_known_by_their_ending() {
        assert!(is_picture(Path::new("a/Shot.PNG")) && is_picture(Path::new("b.jpeg")));
        assert!(!is_picture(Path::new("a.svg")) && !is_picture(Path::new("png")));
    }
}
