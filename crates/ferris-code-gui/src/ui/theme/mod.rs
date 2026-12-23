pub mod fonts;
mod palette;

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Id, Margin, Shadow, Stroke, TextStyle, Vec2,
    Visuals,
};

pub use palette::{DARK, LIGHT, Palette, blend, color, current, hex, is_light, lightness};

const FADE_SECS: f32 = 0.3;

pub fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::MEDIUM.into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install(ctx: &egui::Context) {
    fonts::install(ctx);
    restyle(ctx);
}

pub fn follow(ctx: &egui::Context, light: bool, reduce_motion: bool) {
    let secs = if reduce_motion { 0.0 } else { FADE_SECS };
    let target = if light { 1.0 } else { 0.0 };
    let t = ctx.animate_value_with_time(Id::unique("theme-lightness"), target, secs);
    if t != lightness() {
        palette::set_lightness(t);
        restyle(ctx);
    }
}

pub fn shadow(alpha: u8) -> Color32 {
    dimmed(alpha, 0.28)
}

pub fn scrim(alpha: f32) -> Color32 {
    dimmed(alpha as u8, 0.5)
}

fn dimmed(alpha: u8, on_light: f32) -> Color32 {
    let strength = egui::lerp(1.0..=on_light, lightness());
    Color32::from_black_alpha((f32::from(alpha) * strength).round() as u8)
}

fn restyle(ctx: &egui::Context) {
    ctx.set_theme(if is_light() {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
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
    v.dark_mode = !is_light();
    v.text_options = if is_light() {
        Visuals::light().text_options
    } else {
        Visuals::dark().text_options
    };
    v.override_text_color = None;
    v.panel_fill = bg();
    v.window_fill = surface();
    v.window_stroke = Stroke::new(1.0, input_border());
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.extreme_bg_color = sidebar();
    v.text_edit_bg_color = Some(surface());
    v.faint_bg_color = surface();
    v.code.bg_color = surface();
    v.hyperlink_color = accent_text();
    v.warn_fg_color = yellow();
    v.error_fg_color = red();
    v.selection.bg_fill = accent().gamma_multiply(0.33);
    v.selection.stroke = Stroke::new(1.0, accent_text());
    v.text_cursor.stroke = Stroke::new(1.5, accent_text());
    v.window_shadow = Shadow {
        offset: [0, 16],
        blur: 44,
        spread: 0,
        color: shadow(150),
    };
    v.popup_shadow = v.window_shadow;

    let w = &mut v.widgets;
    w.noninteractive.fg_stroke = Stroke::new(1.0, text());
    w.noninteractive.bg_stroke = Stroke::new(1.0, border());
    w.noninteractive.bg_fill = surface();
    w.noninteractive.weak_bg_fill = surface();
    w.inactive.fg_stroke = Stroke::new(1.0, secondary());
    w.inactive.bg_fill = surface();
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_stroke = Stroke::NONE;
    w.hovered.fg_stroke = Stroke::new(1.0, text());
    w.hovered.bg_fill = selected();
    w.hovered.weak_bg_fill = surface();
    w.hovered.bg_stroke = Stroke::NONE;
    w.active.fg_stroke = Stroke::new(1.0, text());
    w.active.bg_fill = selected();
    w.active.weak_bg_fill = selected();
    w.active.bg_stroke = Stroke::NONE;
    w.open.weak_bg_fill = selected();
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
