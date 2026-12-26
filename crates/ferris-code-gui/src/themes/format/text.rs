use serde::Deserialize;

use crate::themes::format::files::Files;
use crate::ui::theme::fonts::Fonts;

pub const USUAL_SIZE: u32 = 100;
pub const SIZES: std::ops::RangeInclusive<u32> = 80..=150;

pub(in crate::themes) const PART: &str = "text";
pub(in crate::themes) const SLOTS: [(&str, &str); 3] = [
    ("fonts/text", "font"),
    ("fonts/strong", "strong_font"),
    ("fonts/code", "code_font"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub fonts: Fonts,
    pub size: u32,
    pub code_size: u32,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            fonts: Fonts::default(),
            size: USUAL_SIZE,
            code_size: USUAL_SIZE,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Written {
    font: Option<String>,
    strong_font: Option<String>,
    code_font: Option<String>,
    size: Option<u32>,
    code_size: Option<u32>,
}

impl Text {
    pub(super) fn read(written: Written, files: &Files<'_>) -> Result<Self, String> {
        let font = |name: Option<String>, slot| match name {
            Some(name) => files.font(&name).map(Some),
            None => files.font_in(slot),
        };
        let [text, strong, code] = SLOTS.map(|(slot, _)| slot);
        let size = |size: Option<u32>, name| {
            let size = size.unwrap_or(USUAL_SIZE);
            let fits = SIZES.contains(&size).then_some(size);
            fits.ok_or_else(|| {
                let (least, most) = (SIZES.start(), SIZES.end());
                format!("[text] {name} has to be between {least} and {most}.")
            })
        };
        Ok(Self {
            fonts: Fonts {
                text: font(written.font, text)?,
                strong: font(written.strong_font, strong)?,
                code: font(written.code_font, code)?,
            },
            size: size(written.size, "size")?,
            code_size: size(written.code_size, "code_size")?,
        })
    }
}
