mod diff;
mod terminal;

use eframe::egui::{Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

use crate::ui::text::selection;
use crate::ui::theme::{self, color};

pub(in crate::views) use diff::{diff_box, diff_rows};
pub(in crate::views) use terminal::{terminal_box, terminal_line};

const INSET: f32 = 26.0;
const LINE: f32 = 21.0;
fn output_box(ui: &mut Ui, height: f32, draw: impl FnOnce(&mut Ui, Rect)) -> Rect {
    let (outer, place) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height + 8.0),
        Sense::hover(),
    );
    let rect = Rect::from_min_max(
        Pos2::new(outer.left() + INSET, outer.top()),
        Pos2::new(outer.right(), outer.bottom() - 8.0),
    );
    let p = ui.painter();
    p.rect(
        rect,
        10,
        color::code_bg(),
        Stroke::new(1.0, color::border()),
        StrokeKind::Inside,
    );
    let clip = rect.shrink(1.0).intersect(ui.clip_rect());
    let mut inside = ui.new_child(UiBuilder::new().id_salt(place.id).max_rect(rect));
    inside.set_clip_rect(clip);
    draw(&mut inside, rect);
    rect
}

pub(in crate::views) fn text_box(ui: &mut Ui, lines: &[String]) -> Rect {
    let inside = ui.available_width() - INSET - 28.0;
    let text = ui.painter().layout(
        lines.join("\n"),
        theme::mono(12.5),
        color::secondary(),
        inside,
    );
    output_box(ui, text.size().y + 20.0, |ui, rect| {
        let id = ui.make_persistent_id("words");
        let at = rect.min + Vec2::new(14.0, 10.0);
        selection::words(ui, id, rect, at, text, color::secondary());
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use eframe::egui::{Context, Id, RawInput};

    use super::*;

    #[test]
    fn the_words_of_each_box_are_selected_apart() {
        let ctx = Context::default();
        let mut words: Vec<Id> = Vec::new();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            words.clear();
            for _ in 0..3 {
                output_box(ui, LINE, |ui, _| words.push(ui.make_persistent_id("words")));
            }
        });
        output.textures_delta.clear();
        assert_eq!(words.iter().collect::<HashSet<_>>().len(), 3);
    }
}
