mod palette;
mod theme;

use std::cell::Cell;
use std::sync::LazyLock;

use appcui::graphics::{CharAttribute, CharFlags, Color};
use common::client::code::{CodeColors, Rgb};
use serde::{Deserialize, Serialize};
use toml::Table;

use crate::pixels::{Shade, mix, shade};

pub use palette::Palette;
pub use theme::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Light {
    #[default]
    Dark,
    Light,
}

struct Both {
    dark: Palette,
    light: Palette,
}

static FERRIS: LazyLock<Both> = LazyLock::new(|| {
    let written = include_str!("../../../../assets/themes/ferris/theme.toml");
    let written: Table = written.parse().expect("the theme that comes with the app");
    let side = |name: &str| {
        let colors = written.get(name).and_then(|side| side.as_table());
        colors.and_then(Palette::read).expect("every colour")
    };
    Both {
        dark: side("dark"),
        light: side("light"),
    }
});

thread_local! {
    static SHOWN: Cell<Light> = const { Cell::new(Light::Dark) };
}

pub fn show(light: Light) {
    SHOWN.set(light);
}

pub fn light() -> Light {
    SHOWN.get()
}

pub fn colors() -> &'static Palette {
    match SHOWN.get() {
        Light::Dark => &FERRIS.dark,
        Light::Light => &FERRIS.light,
    }
}

pub fn ink(color: Color) -> CharAttribute {
    CharAttribute::with_fore_color(color)
}

pub fn bold(color: Color) -> CharAttribute {
    CharAttribute::new(color, Color::Transparent, CharFlags::Bold)
}

pub fn italic(color: Color) -> CharAttribute {
    CharAttribute::new(color, Color::Transparent, CharFlags::Italic)
}

pub fn on(back: Color, color: Color) -> CharAttribute {
    CharAttribute::with_color(color, back)
}

pub fn between(from: Color, to: Color, share: f64) -> Color {
    painted(mix(shade(from), shade(to), share))
}

pub fn painted(shade: Shade) -> Color {
    let [r, g, b] = shade.map(|part| part.round() as u8);
    Color::RGB(r, g, b)
}

pub fn tinted(light: f64) -> Color {
    let end = if light > 1.0 { [255.0; 3] } else { [0.0; 3] };
    painted(mix(shade(colors().ferris), end, (light - 1.0).abs()))
}

pub fn code_colors() -> CodeColors {
    let p = colors();
    CodeColors {
        text: rgb(p.code_text),
        comment: rgb(p.muted),
        string: rgb(p.diff_add_text),
        number: rgb(p.number),
        keyword: rgb(p.accent_text),
        operator: rgb(p.secondary),
        name: rgb(p.blue),
        function: rgb(p.function),
        added: rgb(p.green),
        removed: rgb(p.red),
        raw: rgb(p.inline_code),
    }
}

pub fn color([r, g, b]: Rgb) -> Color {
    Color::from_rgb(r, g, b)
}

fn rgb(color: Color) -> Rgb {
    match color {
        Color::RGB(r, g, b) => [r, g, b],
        _ => [0; 3],
    }
}
