//! Aspectul aplicației: paleta, fonturile și stilul egui (după designul din Claude Design).

pub mod fonts;

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2,
};

/// Paleta. Numele spun la ce se folosește culoarea, nu cum arată.
pub mod color {
    use eframe::egui::Color32;

    // fundaluri, de la cel mai închis la cel mai deschis
    pub const SIDEBAR: Color32 = Color32::from_rgb(0x0E, 0x0D, 0x0C);
    pub const CODE_BG: Color32 = Color32::from_rgb(0x0E, 0x0D, 0x0C);
    pub const BG: Color32 = Color32::from_rgb(0x14, 0x13, 0x12);
    /// Panoul de previzualizare (puțin mai închis decât conversația).
    pub const PREVIEW_BG: Color32 = Color32::from_rgb(0x10, 0x0F, 0x0E);
    pub const TASKS_BG: Color32 = Color32::from_rgb(0x17, 0x16, 0x15);
    pub const SURFACE: Color32 = Color32::from_rgb(0x1C, 0x1A, 0x19);
    pub const SELECTED: Color32 = Color32::from_rgb(0x24, 0x21, 0x1F);
    pub const SEGMENT_ON: Color32 = Color32::from_rgb(0x2A, 0x26, 0x24);

    // linii
    pub const DIVIDER: Color32 = Color32::from_rgb(0x1F, 0x1D, 0x1B);
    pub const BORDER: Color32 = Color32::from_rgb(0x2A, 0x27, 0x25);
    pub const INPUT_BORDER: Color32 = Color32::from_rgb(0x34, 0x31, 0x2E);

    // text
    pub const TEXT: Color32 = Color32::from_rgb(0xED, 0xE9, 0xE4);
    pub const TEXT_ROW: Color32 = Color32::from_rgb(0xCF, 0xC9, 0xC2);
    pub const SECONDARY: Color32 = Color32::from_rgb(0xB5, 0xAF, 0xA8);
    pub const NOTE: Color32 = Color32::from_rgb(0xA9, 0xA3, 0x9C);
    pub const MUTED: Color32 = Color32::from_rgb(0x8F, 0x88, 0x81);
    pub const DISABLED: Color32 = Color32::from_rgb(0x7F, 0x79, 0x73);
    pub const CODE_TEXT: Color32 = Color32::from_rgb(0xE6, 0xE1, 0xDA);

    // accent (Ferris)
    pub const ACCENT: Color32 = Color32::from_rgb(0xE8, 0x64, 0x2C);
    pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xF0, 0x85, 0x52);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xF6, 0xA2, 0x7A);
    pub const ON_ACCENT: Color32 = Color32::from_rgb(0x14, 0x0E, 0x0B);
    pub const INLINE_CODE: Color32 = Color32::from_rgb(0xF0, 0xA2, 0x7E);
    pub const FERRIS: Color32 = Color32::from_rgb(0xF7, 0x4C, 0x00);

    // stări
    pub const GREEN: Color32 = Color32::from_rgb(0x8F, 0xCB, 0x7F);
    pub const GREEN_BADGE: Color32 = Color32::from_rgb(0x22, 0x36, 0x1F);
    pub const DIFF_ADD_BG: Color32 = Color32::from_rgb(0x17, 0x22, 0x17);
    pub const DIFF_ADD_TEXT: Color32 = Color32::from_rgb(0xA8, 0xD9, 0x9A);
    pub const DIFF_ADD_GUTTER: Color32 = Color32::from_rgb(0x74, 0xA3, 0x6A);
    pub const RED: Color32 = Color32::from_rgb(0xE8, 0x79, 0x6B);
    pub const DIFF_DEL_BG: Color32 = Color32::from_rgb(0x2A, 0x16, 0x14);
    pub const DIFF_DEL_TEXT: Color32 = Color32::from_rgb(0xE8, 0xA0, 0x96);
    pub const DIFF_DEL_GUTTER: Color32 = Color32::from_rgb(0xB0, 0x6A, 0x60);
    pub const BLUE: Color32 = Color32::from_rgb(0x8D, 0xBD, 0xE8);
    pub const YELLOW: Color32 = Color32::from_rgb(0xF2, 0xB5, 0x3B);
    pub const NUMBER: Color32 = Color32::from_rgb(0xE8, 0xC0, 0x7D);
}

/// Fontul de text (IBM Plex Sans sau înlocuitorul lui).
pub fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Varianta medium, pentru titluri și etichete.
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::MEDIUM.into()))
}

/// Fontul monospace (IBM Plex Mono sau înlocuitorul lui).
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Încarcă fonturile și aplică stilul. Se cheamă o dată, la pornire.
pub fn install(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(apply);
}

fn apply(style: &mut egui::Style) {
    use color::*;

    style.text_styles = [
        (TextStyle::Small, sans(12.0)),
        (TextStyle::Body, sans(14.5)),
        (TextStyle::Button, sans(14.0)),
        (TextStyle::Monospace, mono(13.0)),
        (TextStyle::Heading, medium(20.0)),
    ]
    .into();

    let s = &mut style.spacing;
    s.item_spacing = Vec2::new(8.0, 6.0);
    s.button_padding = Vec2::new(8.0, 4.0);
    s.interact_size.y = 30.0;
    s.window_margin = Margin::same(14);
    s.menu_margin = Margin::same(6);
    s.scroll = egui::style::ScrollStyle::floating();
    s.scroll.floating_width = 6.0;

    let v = &mut style.visuals;
    v.dark_mode = true;
    v.override_text_color = None;
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, INPUT_BORDER);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.extreme_bg_color = SIDEBAR;
    v.text_edit_bg_color = Some(SURFACE);
    v.faint_bg_color = SURFACE;
    v.code.bg_color = SURFACE;
    v.hyperlink_color = ACCENT_TEXT;
    v.warn_fg_color = YELLOW;
    v.error_fg_color = RED;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xE8, 0x64, 0x2C, 0x55);
    v.selection.stroke = Stroke::new(1.0, ACCENT_TEXT);
    v.text_cursor.stroke = Stroke::new(1.5, ACCENT_TEXT);
    v.window_shadow = Shadow {
        offset: [0, 16],
        blur: 44,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    v.popup_shadow = v.window_shadow;

    let w = &mut v.widgets;
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.inactive.fg_stroke = Stroke::new(1.0, SECONDARY);
    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_stroke = Stroke::NONE;
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.bg_fill = SELECTED;
    w.hovered.weak_bg_fill = SURFACE;
    w.hovered.bg_stroke = Stroke::NONE;
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.bg_fill = SELECTED;
    w.active.weak_bg_fill = SELECTED;
    w.active.bg_stroke = Stroke::NONE;
    w.open.weak_bg_fill = SELECTED;
    for wv in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        wv.corner_radius = CornerRadius::same(8);
        wv.expansion = 0.0;
    }
}
