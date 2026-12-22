use eframe::egui::{
    Align2, CornerRadius, CursorIcon, Painter, Rect, Role, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::state::ThemeChoice;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, DARK, LIGHT, Palette, color};
use crate::views::ViewContext;

const GAP: f32 = 12.0;
const PREVIEW: f32 = 104.0;
const LABEL: f32 = 34.0;
const ROUND: u8 = 9;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ui.add_space(8.0);
    let count = ThemeChoice::ALL.len() as f32;
    let width = (ui.available_width() - GAP * (count - 1.0)) / count;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for choice in ThemeChoice::ALL {
            if card(ui, choice, cx.state.prefs.theme == choice, width) {
                cx.state.prefs.theme = choice;
            }
        }
    });
    ui.add_space(6.0);
}

fn card(ui: &mut Ui, choice: ThemeChoice, selected: bool, width: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PREVIEW + LABEL), Sense::click());
    let label = choice.label();
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, label));
    let p = ui.painter();
    let preview = Rect::from_min_size(rect.min, vec2(width, PREVIEW));
    match choice {
        ThemeChoice::Dark => window(p, preview, &DARK),
        ThemeChoice::Light => window(p, preview, &LIGHT),
        ThemeChoice::System => {
            let (left, right) = preview.split_left_right_at_fraction(0.5);
            window(
                &p.with_clip_rect(left.intersect(p.clip_rect())),
                preview,
                &DARK,
            );
            window(
                &p.with_clip_rect(right.intersect(p.clip_rect())),
                preview,
                &LIGHT,
            );
        }
    }
    let border = if selected {
        Stroke::new(2.0, color::accent())
    } else if resp.hovered() {
        Stroke::new(1.0, color::muted())
    } else {
        Stroke::new(1.0, color::input_border())
    };
    p.rect_stroke(preview, ROUND, border, StrokeKind::Outside);

    let y = preview.bottom() + LABEL / 2.0 + 3.0;
    let fg = if selected {
        color::text()
    } else {
        color::secondary()
    };
    let at = pos2(preview.left() + 2.0, y);
    let text = p.text(at, Align2::LEFT_CENTER, label, theme::sans(13.5), fg);
    if selected {
        let mark = Rect::from_center_size(pos2(text.right() + 14.0, y), vec2(14.0, 14.0));
        icons::paint(p, mark, Icon::Check, color::accent_text());
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn window(p: &Painter, r: Rect, c: &Palette) {
    p.rect_filled(r, ROUND, c.bg);
    let side = Rect::from_min_max(r.min, pos2(r.left() + r.width() * 0.3, r.bottom()));
    let left_only = CornerRadius {
        nw: ROUND,
        sw: ROUND,
        ne: 0,
        se: 0,
    };
    p.rect_filled(side, left_only, c.sidebar);
    p.vline(side.right(), r.y_range(), Stroke::new(1.0, c.border));

    let bar = |x: f32, y: f32, w: f32, fill| {
        let at = pos2(r.left() + r.width() * x, r.top() + y);
        p.rect_filled(Rect::from_min_size(at, vec2(r.width() * w, 5.0)), 2, fill);
    };
    bar(0.05, 14.0, 0.14, c.accent);
    for (i, w) in [0.19, 0.15, 0.18].into_iter().enumerate() {
        bar(
            0.05,
            28.0 + 12.0 * i as f32,
            w,
            c.disabled.gamma_multiply(0.6),
        );
    }
    bar(0.38, 18.0, 0.34, c.text);
    bar(0.38, 31.0, 0.5, c.disabled.gamma_multiply(0.6));
    bar(0.38, 43.0, 0.42, c.disabled.gamma_multiply(0.6));

    let input = Rect::from_min_max(
        pos2(r.left() + r.width() * 0.38, r.bottom() - 34.0),
        pos2(r.right() - r.width() * 0.07, r.bottom() - 12.0),
    );
    p.rect(
        input,
        6,
        c.surface,
        Stroke::new(1.0, c.input_border),
        StrokeKind::Inside,
    );
    let send = Rect::from_center_size(
        pos2(input.right() - 10.0, input.center().y),
        vec2(11.0, 11.0),
    );
    p.rect_filled(send, 3, c.accent);
}
