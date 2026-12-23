use eframe::egui::{Align, Align2, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2, vec2};

use crate::state::SettingsState;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, TextField, submitted};

pub(in crate::views::settings) fn key_field(
    ui: &mut Ui,
    settings: &mut SettingsState,
    hint: &str,
) -> bool {
    let shown = settings.show_key;
    let resp = TextField::new("API key")
        .hint(hint)
        .font(theme::mono(13.0))
        .password(!shown)
        .reserved(34.0)
        .show(ui, &mut settings.key);
    if std::mem::take(&mut settings.focus_key) {
        resp.request_focus();
    }
    let enter = submitted(ui, &resp);
    let (icon, label) = if shown {
        (Icon::EyeOff, "Hide key")
    } else {
        (Icon::Eye, "Show key")
    };
    let eye = Rect::from_center_size(
        resp.rect.right_center() + vec2(26.0, 0.0),
        Vec2::splat(30.0),
    );
    let eye = ui.new_child(UiBuilder::new().max_rect(eye)).add(
        IconButton::new(icon, label)
            .size(30.0, 16.0)
            .color(color::muted()),
    );
    if eye.clicked() {
        settings.show_key = !shown;
    }
    enter
}

pub(in crate::views::settings) fn saved_key(ui: &mut Ui, saved: &str) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    let label = p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        "Saved as",
        theme::sans(12.5),
        color::muted(),
    );
    p.text(
        rect.left_center() + vec2(label.width() + 7.0, 0.0),
        Align2::LEFT_CENTER,
        saved,
        theme::mono(12.0),
        color::secondary(),
    );
    let mut end = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.with_max_x(rect.right() + 8.0))
            .layout(Layout::right_to_left(Align::Center)),
    );
    let font = theme::sans(12.5);
    widgets::text_button(&mut end, "Remove key", font, color::red(), "Remove key").clicked()
}

pub(in crate::views::settings) fn key_link(ui: &mut Ui, page: &str) {
    let shown = page.split("://").last().unwrap_or(page);
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.spacing_mut().item_spacing.x = 5.0;
        let font = theme::sans(12.5);
        let before = RichText::new("You can get a key at").font(font.clone());
        ui.label(before.color(color::muted()));
        let link = RichText::new(shown).font(font).color(color::accent_text());
        ui.hyperlink_to(link, page);
    });
}
