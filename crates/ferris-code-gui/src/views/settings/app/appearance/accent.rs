use eframe::egui::color_picker::{Alpha, color_picker_color32};
use eframe::egui::{
    Color32, CursorIcon, Id, Rect, RectAlign, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo,
};

use crate::themes::format::colors::{parse, written};
use crate::themes::{Look, LookChoice};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color, hex};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::setting;

const COLORS: [(u32, &str); 7] = [
    (0xE8642C, "Orange"),
    (0xE5484D, "Red"),
    (0xD6568F, "Pink"),
    (0x8B6CEF, "Violet"),
    (0x3E82F0, "Blue"),
    (0x1F9E96, "Teal"),
    (0x4B9E5A, "Green"),
];
const DOT: f32 = 22.0;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    setting(
        ui,
        "Accent colour",
        "For buttons, links and marks.",
        330.0,
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let chosen = cx.state.prefs.look.accent.as_deref().and_then(parse);
            let usual = of_the_theme(cx);
            let is_usual = chosen.is_none_or(|chosen| chosen == usual);
            let known = COLORS.iter().any(|(rgb, _)| chosen == Some(hex(*rgb)));
            own(ui, cx, chosen.filter(|_| !known && !is_usual));
            for (rgb, name) in COLORS.into_iter().rev() {
                let shown = hex(rgb);
                if shown != usual && dot(ui, Some(shown), chosen == Some(shown), name).clicked() {
                    cx.state.prefs.look.accent = Some(written(shown));
                }
            }
            if dot(ui, Some(usual), is_usual, "From the theme").clicked() {
                cx.state.prefs.look.accent = None;
            }
        },
    );
}

fn of_the_theme(cx: &ViewContext<'_>) -> Color32 {
    let theme = cx.state.appearance.library.find(&cx.state.prefs.look.theme);
    let look = theme.map(|theme| Look::of(&theme, &LookChoice::default()));
    look.map_or_else(color::accent, |look| {
        look.palette(look.is_light(theme::is_light())).accent
    })
}

fn own(ui: &mut Ui, cx: &mut ViewContext<'_>, chosen: Option<Color32>) {
    let button = dot(ui, chosen, chosen.is_some(), "Any other colour");
    if chosen.is_none() {
        let mark = Rect::from_center_size(button.rect.center(), Vec2::splat(12.0));
        icons::paint(ui.painter(), mark, Icon::Plus, color::secondary());
    }
    let id = Id::unique("own-accent");
    widgets::dropdown(&button, id, RectAlign::BOTTOM_END, 240.0, |ui| {
        let mut picked = chosen.unwrap_or_else(color::accent);
        ui.spacing_mut().slider_width = ui.available_width();
        if color_picker_color32(ui, &mut picked, Alpha::Opaque) {
            cx.state.prefs.look.accent = Some(written(picked));
        }
    });
}

fn dot(ui: &mut Ui, fill: Option<Color32>, is_chosen: bool, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(DOT + 6.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_chosen, label));
    let p = ui.painter();
    let center = rect.center();
    match fill {
        Some(fill) => {
            p.circle_filled(center, DOT / 2.0, fill);
        }
        None => {
            p.circle(
                center,
                DOT / 2.0,
                color::sidebar(),
                Stroke::new(1.0, color::input_border()),
            );
        }
    }
    let ring = match is_chosen {
        true => Some(Stroke::new(2.0, color::text())),
        false => resp.hovered().then(|| Stroke::new(1.0, color::muted())),
    };
    if let Some(ring) = ring {
        p.circle_stroke(center, DOT / 2.0 + 3.0, ring);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}
