use std::path::PathBuf;

const FOLDER: &str = "/System/Library/Fonts";

pub const SANS: &[&str] = &["SFNS.ttf"];
pub const SANS_MEDIUM: &[&str] = &[];
pub const MONO: &[&str] = &["SFNSMono.ttf"];

pub fn find(name: &str) -> Option<PathBuf> {
    let font = PathBuf::from(FOLDER).join(name);
    font.is_file().then_some(font)
}
