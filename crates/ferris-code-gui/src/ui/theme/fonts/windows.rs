use std::path::PathBuf;

const FOLDER: &str = "C:/Windows/Fonts";

pub const SANS: &[&str] = &["segoeui.ttf"];
pub const SANS_MEDIUM: &[&str] = &["seguisb.ttf"];
pub const MONO: &[&str] = &["CascadiaMono.ttf", "consola.ttf"];

pub fn find(name: &str) -> Option<PathBuf> {
    let font = PathBuf::from(FOLDER).join(name);
    font.is_file().then_some(font)
}
