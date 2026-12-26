use std::ops::RangeInclusive;

use eframe::egui::{Align2, Id, RectAlign, Sense, Ui, vec2};

use crate::themes::format::text::SIZES;
use crate::themes::look::choice::FontChoice;
use crate::ui::icons::Icon;
use crate::ui::theme::fonts::Kind;
use crate::ui::theme::fonts::installed::Family;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, MenuRow, TextField};
use crate::views::ViewContext;
use crate::views::settings::controls::{note, select_button, setting};

const WIDTH: f32 = 230.0;
const STEP: u32 = 5;
const USUAL: &str = "From the theme";

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let look = cx.state.appearance.look.clone();
    let explained = "Any font installed on this computer.";
    setting(ui, "Text font", explained, WIDTH, |ui| {
        font(ui, cx, Kind::Text);
    });
    setting(ui, "Text size", "For everything but code.", WIDTH, |ui| {
        if let Some(size) = stepper(ui, look.text.size, SIZES) {
            cx.state.prefs.look.text_size = Some(size);
        }
    });
    let explained = "Fonts with letters of the same width.";
    setting(ui, "Code font", explained, WIDTH, |ui| {
        font(ui, cx, Kind::Code);
    });
    setting(ui, "Code size", "For code and commands.", WIDTH, |ui| {
        if let Some(size) = stepper(ui, look.text.code_size, SIZES) {
            cx.state.prefs.look.code_size = Some(size);
        }
    });
}

fn chosen<'a>(cx: &'a mut ViewContext<'_>, kind: Kind) -> &'a mut Option<FontChoice> {
    match kind {
        Kind::Text => &mut cx.state.prefs.look.text_font,
        Kind::Code => &mut cx.state.prefs.look.code_font,
    }
}

fn font(ui: &mut Ui, cx: &mut ViewContext<'_>, kind: Kind) {
    let now = chosen(cx, kind).as_ref().map(|font| font.name.clone());
    let button = select_button(ui, now.as_deref().unwrap_or(USUAL), WIDTH);
    if button.clicked() {
        cx.state.appearance.sought_font.clear();
    }
    let id = Id::unique(("font-menu", kind == Kind::Code));
    widgets::dropdown(&button, id, RectAlign::BOTTOM_END, 280.0, |ui| {
        let field = TextField::new("Search the fonts")
            .hint("Search")
            .height(34.0)
            .show(ui, &mut cx.state.appearance.sought_font);
        if button.clicked() {
            field.request_focus();
        }
        ui.add_space(4.0);
        if let Some(picked) = list(ui, cx, kind, now.as_deref()) {
            *chosen(cx, kind) = picked;
            ui.close();
        }
    });
}

fn list(
    ui: &mut Ui,
    cx: &ViewContext<'_>,
    kind: Kind,
    now: Option<&str>,
) -> Option<Option<FontChoice>> {
    let Some(families) = cx.state.appearance.fonts.families() else {
        note(ui, "Looking for fonts…");
        return None;
    };
    let sought = cx.state.appearance.sought_font.trim().to_lowercase();
    let fits = |family: &&Family| {
        (kind == Kind::Text || family.kind == Kind::Code)
            && family.name.to_lowercase().contains(&sought)
    };
    let found: Vec<&Family> = families.iter().filter(fits).collect();
    let first = usize::from(sought.is_empty());
    let mut picked = None;
    widgets::menu_rows(ui, found.len() + first, |ui, i| {
        let family = i.checked_sub(first).map(|i| found[i]);
        let name = family.map_or(USUAL, |family| &family.name);
        let is_chosen = now == family.map(|family| family.name.as_str());
        if MenuRow::new(name).selected(is_chosen).show(ui).clicked() {
            picked = Some(family.map(FontChoice::of));
        }
    });
    if found.is_empty() && first == 0 {
        note(ui, "No font with this name.");
    }
    picked
}

fn stepper(ui: &mut Ui, size: u32, sizes: RangeInclusive<u32>) -> Option<u32> {
    let mut wanted = size;
    let button = |icon, label| IconButton::new(icon, label).size(32.0, 14.0);
    if ui.add(button(Icon::Plus, "Larger")).clicked() {
        wanted = (size / STEP + 1) * STEP;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(52.0, 32.0), Sense::hover());
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("{size}%"),
        theme::sans(13.5),
        color::text(),
    );
    if ui.add(button(Icon::Minus, "Smaller")).clicked() {
        wanted = size.div_ceil(STEP).saturating_sub(1) * STEP;
    }
    let wanted = wanted.clamp(*sizes.start(), *sizes.end());
    (wanted != size).then_some(wanted)
}
