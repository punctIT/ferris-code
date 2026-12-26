mod slots;

use std::fs;
use std::path::{Component, Path, PathBuf};

use image::ImageReader;

use crate::ui::theme::fonts::{self, FontFile};

pub const PICTURES: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];
pub(in crate::themes) const FONTS: [&str; 2] = ["ttf", "otf"];

pub(super) struct Files<'a>(Option<&'a Path>);

impl<'a> Files<'a> {
    pub(super) fn new(folder: Option<&'a Path>) -> Self {
        Self(folder)
    }

    pub(super) fn picture(&self, name: &str) -> Result<PathBuf, String> {
        let path = self.find(name, &PICTURES)?;
        let problem = || format!("{name} is not a picture that can be opened.");
        is_picture(&path).then_some(path).ok_or_else(problem)
    }

    pub(super) fn font(&self, name: &str) -> Result<FontFile, String> {
        let font = FontFile::at(self.find(name, &FONTS)?);
        match fonts::load(&font) {
            Some(_) => Ok(font),
            None => Err(format!("{name} is not a font that can be opened.")),
        }
    }

    fn find(&self, name: &str, endings: &[&str]) -> Result<PathBuf, String> {
        let path = self.reach(name)?;
        if !path.is_file() {
            return Err(missing(name));
        }
        if !has_ending(&path, endings) {
            let endings = endings.join(", ");
            return Err(format!("{name} has to be one of: {endings}."));
        }
        Ok(path)
    }

    fn reach(&self, name: &str) -> Result<PathBuf, String> {
        let folder = self.0.ok_or_else(|| missing(name))?;
        let written = name.replace('\\', "/");
        let mut path = folder.to_owned();
        for part in Path::new(&written).components() {
            match part {
                Component::CurDir => {}
                Component::Normal(part) => {
                    let next = child(&path, &part.to_string_lossy());
                    path = next.ok_or_else(|| missing(name))?;
                }
                _ => return Err(outside(name)),
            }
        }
        let real = |path: &Path| path.canonicalize().ok();
        let stays = real(&path).zip(real(folder));
        if !stays.is_some_and(|(path, folder)| path.starts_with(folder)) {
            return Err(outside(name));
        }
        Ok(path)
    }
}

pub fn is_picture(path: &Path) -> bool {
    side_of(path).is_some()
}

pub(super) fn side_of(path: &Path) -> Option<u32> {
    let reader = ImageReader::open(path).and_then(ImageReader::with_guessed_format);
    let (width, height) = reader.ok()?.into_dimensions().ok()?;
    Some(width.max(height))
}

fn missing(name: &str) -> String {
    format!("The file {name} is missing from the theme's folder.")
}

fn outside(name: &str) -> String {
    format!("{name} is outside the theme's folder.")
}

pub(in crate::themes) fn has_ending(path: &Path, endings: &[&str]) -> bool {
    let ending = path.extension().unwrap_or_default().to_string_lossy();
    endings.contains(&ending.to_lowercase().as_str())
}

pub(in crate::themes) fn place_of(folder: &Path, name: &str) -> PathBuf {
    let next = |path: PathBuf, part| child(&path, part).unwrap_or_else(|| path.join(part));
    name.split('/').fold(folder.to_owned(), next)
}

pub(in crate::themes) fn child(folder: &Path, name: &str) -> Option<PathBuf> {
    let exact = folder.join(name);
    if exact.exists() {
        return Some(exact);
    }
    let wanted = name.to_lowercase();
    let mut entries = fs::read_dir(folder).ok()?.flatten();
    entries
        .find(|entry| entry.file_name().to_string_lossy().to_lowercase() == wanted)
        .map(|entry| entry.path())
}
