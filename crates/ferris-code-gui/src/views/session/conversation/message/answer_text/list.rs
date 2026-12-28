use eframe::egui::{
    self, Align, Layout, Rect, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};

use crate::ui::icons::{self, Icon};
use crate::ui::text::markdown::{Item, Piece};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::conversation::message::answer_text::line::{LINE, SIZE};
use crate::views::session::conversation::message::answer_text::pieces;

const INDENT: f32 = 26.0;

fn indented(ui: &mut Ui, indent: f32, inside: impl FnOnce(&mut Ui)) -> Rect {
    let mut area = ui.available_rect_before_wrap();
    let left = area.left();
    area.min.x += indent;
    let place = UiBuilder::new()
        .max_rect(area)
        .layout(Layout::top_down(Align::Min));
    let rect = ui.scope_builder(place, inside).response.rect;
    rect.with_min_x(left)
}

pub(super) fn quote(ui: &mut Ui, cx: &mut ViewContext<'_>, inside: &[Piece]) {
    let rect = indented(ui, 16.0, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        pieces(ui, cx, inside);
    });
    let bar = Rect::from_min_size(rect.min, vec2(3.0, rect.height()));
    ui.painter().rect_filled(bar, 2, color::input_border());
}

pub(super) fn bullets(ui: &mut Ui, cx: &mut ViewContext<'_>, first: Option<u64>, items: &[Item]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (i, item) in items.iter().enumerate() {
            let number = first.map(|first| first.saturating_add(i as u64));
            let rect = ui
                .push_id(i, |ui| {
                    indented(ui, INDENT, |ui| {
                        ui.set_min_height(SIZE * LINE);
                        pieces(ui, cx, &item.pieces);
                    })
                })
                .inner;
            marker(ui, rect, number, item.done);
        }
    });
}

fn marker(ui: &Ui, item: Rect, number: Option<u64>, done: Option<bool>) {
    let p = ui.painter();
    let y = item.top() + SIZE * LINE / 2.0;
    if let Some(done) = done {
        let mark = Rect::from_center_size(pos2(item.left() + 9.0, y), Vec2::splat(15.0));
        let edge = Stroke::new(1.3, color::input_border());
        if done {
            p.rect_filled(mark, 4, color::accent());
            icons::paint(p, mark.shrink(2.5), Icon::Check, color::on_accent());
        } else {
            p.rect_stroke(mark, 4, edge, StrokeKind::Inside);
        }
        return;
    }
    match number {
        Some(number) => {
            let right = pos2(item.left() + INDENT - 7.0, y);
            let anchor = egui::Align2::RIGHT_CENTER;
            let text = format!("{number}.");
            p.text(right, anchor, text, theme::sans(SIZE), color::muted());
        }
        None => {
            let dot = pos2(item.left() + 11.0, y);
            p.circle_filled(dot, 2.4, color::muted());
        }
    }
}
