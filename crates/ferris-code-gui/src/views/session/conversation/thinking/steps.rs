use eframe::egui::{Label, RichText, Sense, Ui, pos2, vec2};

use common::Block;

use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets;

const STEP: f32 = 20.0;
const AFTER_THE_DOT: f32 = 14.0;
const FAINT: f32 = 0.78;

pub fn has_steps(blocks: &[Block]) -> bool {
    blocks
        .iter()
        .any(|block| matches!(block, Block::Thoughts(_) | Block::Tool(_) | Block::Agent(_)))
}

pub fn steps(ui: &mut Ui, blocks: &[Block]) {
    ui.set_width(ui.available_width());
    ui.multiply_opacity(FAINT);
    ui.spacing_mut().item_spacing.y = 6.0;
    for block in blocks {
        match block {
            Block::Thoughts(thoughts) => {
                for part in parts(&thoughts.text) {
                    let words = RichText::new(part.replace("**", ""));
                    let words = words.font(theme::sans(12.5)).color(color::secondary());
                    selection::label(ui, Label::new(words).wrap());
                }
            }
            Block::Tool(call) => step(ui, call.kind.label(), &call.target),
            Block::Agent(agent) => step(ui, "Agent", &agent.title),
            Block::Letter(letter) => step(ui, "Message from", letter.from.name()),
            _ => {}
        }
    }
}

fn parts(text: &str) -> impl Iterator<Item = &str> {
    let parts = text.split("\n\n").map(str::trim);
    parts.filter(|part| !part.is_empty())
}

fn step(ui: &mut Ui, what: &str, about: &str) {
    let size = vec2(ui.available_width(), STEP);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(row) {
        return;
    }
    let (p, middle) = (ui.painter(), row.center().y);
    p.circle_filled(pos2(row.left() + 3.0, middle), 2.0, color::muted());
    let mut left = row.left() + AFTER_THE_DOT;
    for (text, font) in [(what, theme::medium(12.5)), (about, theme::mono(11.5))] {
        let text = widgets::truncated(p, text, font, color::muted(), row.right() - left);
        let after = left + text.size().x + 8.0;
        p.galley(
            pos2(left, middle - text.size().y / 2.0),
            text,
            color::muted(),
        );
        left = after;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thoughts_are_split_where_a_line_is_empty() {
        let text = "\nFirst\nstill first\n\n\n\nSecond\n\n";
        assert_eq!(
            parts(text).collect::<Vec<_>>(),
            ["First\nstill first", "Second"]
        );
        assert!(!has_steps(&[Block::Text("Hi".into())]));
        assert!(has_steps(&[Block::Thoughts(common::Thoughts::default())]));
    }
}
