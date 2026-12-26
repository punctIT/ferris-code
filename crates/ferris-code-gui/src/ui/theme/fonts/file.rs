use std::fs;
use std::path::PathBuf;

use eframe::egui::FontData;
use eframe::egui::epaint::text::VariationCoords;
use serde::{Deserialize, Serialize};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

const HEAVIEST_FILE: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontFile {
    pub path: PathBuf,
    #[serde(default)]
    pub index: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Code,
}

impl FontFile {
    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            index: 0,
            weight: None,
        }
    }
}

pub fn load(font: &FontFile) -> Option<FontData> {
    let size = fs::metadata(&font.path).ok()?.len();
    if size > HEAVIEST_FILE {
        return None;
    }
    let bytes = fs::read(&font.path).ok()?;
    kind(&bytes, font.index)?;
    let mut data = FontData::from_owned(bytes);
    data.index = font.index;
    if let Some(weight) = font.weight {
        data.tweak.coords = VariationCoords::new([(b"wght", f32::from(weight))]);
    }
    Some(data)
}

pub(super) fn kind(bytes: &[u8], index: u32) -> Option<Kind> {
    let font = FontRef::from_index(bytes, index).ok()?;
    let letter = font.charmap().map('a')?;
    font.outline_glyphs().get(letter)?;
    let metrics = font.metrics(Size::unscaled(), LocationRef::default());
    Some(match metrics.is_monospace {
        true => Kind::Code,
        false => Kind::Text,
    })
}
