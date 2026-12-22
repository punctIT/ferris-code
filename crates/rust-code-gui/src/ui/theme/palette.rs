use std::sync::atomic::{AtomicU32, Ordering};

use eframe::egui::Color32;

static LIGHTNESS: AtomicU32 = AtomicU32::new(0);

pub fn lightness() -> f32 {
    f32::from_bits(LIGHTNESS.load(Ordering::Relaxed))
}

pub(super) fn set_lightness(t: f32) {
    LIGHTNESS.store(t.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}

pub fn is_light() -> bool {
    lightness() >= 0.5
}

pub fn current() -> &'static Palette {
    if is_light() { &LIGHT } else { &DARK }
}

pub fn blend(dark: Color32, light: Color32) -> Color32 {
    match lightness() {
        t if t <= 0.0 => dark,
        t if t >= 1.0 => light,
        t => dark.lerp_to_gamma(light, t),
    }
}

pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

macro_rules! palettes {
    ($($name:ident: $dark:literal, $light:literal;)*) => {
        pub struct Palette {
            $(pub $name: Color32,)*
        }

        pub static DARK: Palette = Palette { $($name: hex($dark),)* };
        pub static LIGHT: Palette = Palette { $($name: hex($light),)* };

        #[allow(dead_code)]
        pub mod color {
            use eframe::egui::Color32;

            use super::{DARK, LIGHT, blend};

            $(pub fn $name() -> Color32 {
                blend(DARK.$name, LIGHT.$name)
            })*
        }
    };
}

palettes! {
    sidebar:         0x0E0D0C, 0xF2EDE5;
    code_bg:         0x0E0D0C, 0xF6F2EB;
    bg:              0x141312, 0xFBF8F3;
    preview_bg:      0x100F0E, 0xF7F3EC;
    tasks_bg:        0x171615, 0xF6F2EB;
    surface:         0x1C1A19, 0xFFFFFF;
    selected:        0x24211F, 0xEBE4DA;
    segment_on:      0x2A2624, 0xFFFFFF;

    divider:         0x1F1D1B, 0xEBE5DC;
    border:          0x2A2725, 0xE0D8CC;
    input_border:    0x34312E, 0xD2C8BA;

    text:            0xEDE9E4, 0x231E1A;
    strong:          0xFFFFFF, 0x000000;
    text_row:        0xCFC9C2, 0x3A332D;
    secondary:       0xB5AFA8, 0x574E46;
    note:            0xA9A39C, 0x645A51;
    muted:           0x8F8881, 0x6E645B;
    disabled:        0x7F7973, 0x8F857B;
    code_text:       0xE6E1DA, 0x2B2621;

    accent:          0xE8642C, 0xCC4A12;
    accent_text:     0xF08552, 0xB5400D;
    accent_hover:    0xF6A27A, 0xB23E0D;
    on_accent:       0x140E0B, 0xFFFFFF;
    inline_code:     0xF0A27E, 0xA63A0B;
    ferris:          0xF74C00, 0xF74C00;

    green:           0x8FCB7F, 0x37752A;
    green_badge:     0x22361F, 0xDCEBD3;
    diff_add_bg:     0x172217, 0xE7F2E0;
    diff_add_text:   0xA8D99A, 0x2C5E1F;
    diff_add_gutter: 0x74A36A, 0x54803F;
    red:             0xE8796B, 0xB3362A;
    diff_del_bg:     0x2A1614, 0xFAE6E2;
    diff_del_text:   0xE8A096, 0x8E2A20;
    diff_del_gutter: 0xB06A60, 0xA8554B;
    blue:            0x8DBDE8, 0x2563A6;
    yellow:          0xF2B53B, 0xB97F10;
    number:          0xE8C07D, 0x8F5A08;
    function:        0xC9AEF2, 0x6B3FB0;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color32) -> f32 {
        let linear = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_is_readable_in_both_themes() {
        for (name, p) in [("dark", &DARK), ("light", &LIGHT)] {
            for (what, text, back) in [
                ("text", p.text, p.bg),
                ("secondary", p.secondary, p.sidebar),
                ("note", p.note, p.selected),
                ("muted", p.muted, p.sidebar),
                ("muted on surface", p.muted, p.surface),
                ("accent text", p.accent_text, p.surface),
                ("button", p.on_accent, p.accent),
                ("inline code", p.inline_code, p.surface),
                ("green", p.green, p.bg),
                ("red", p.red, p.bg),
                ("blue", p.blue, p.surface),
                ("added line", p.diff_add_text, p.diff_add_bg),
                ("removed line", p.diff_del_text, p.diff_del_bg),
                ("number", p.number, p.code_bg),
                ("function", p.function, p.code_bg),
            ] {
                let ratio = contrast(text, back);
                assert!(ratio >= 4.5, "{name} {what}: {ratio:.2}");
            }
        }
    }
}
