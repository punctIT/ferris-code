use eframe::egui::{Frame, Margin, Rect, ScrollArea, Ui, Vec2, pos2};

use common::{Block, Message, SessionId};

use crate::state::{Action, ToolKey};
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::thinking::status::elapsed;
use crate::views::session::conversation::thinking::steps::steps;

const TALLEST: f32 = 360.0;
const INSET: f32 = 26.0;

pub fn thought(ui: &mut Ui, cx: &mut ViewContext<'_>, session: SessionId, answer: &Message) {
    let Some((block, seconds)) = how_long(&answer.blocks) else {
        return;
    };
    let key = ToolKey {
        session,
        message: answer.id,
        block,
    };
    let open = cx.state.tool_expanded(key, false);
    let id = eframe::egui::Id::unique(("thought", key));
    let openness = motion::unfolded(ui.ctx(), id, open, cx.state.reduce_motion);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let label = format!("Thought for {}", elapsed(seconds));
        let row = widgets::row(ui, 28.0, &label, |p, rect, _| {
            let center = pos2(rect.left() + 12.0, rect.center().y);
            let area = Rect::from_center_size(center, Vec2::splat(12.0));
            let icon = if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            icons::paint(p, area, icon, color::muted());
            let text = p.layout_no_wrap(label.clone(), theme::sans(13.0), color::muted());
            let top = rect.center().y - text.size().y / 2.0;
            p.galley(pos2(rect.left() + INSET, top), text, color::muted());
        });
        if row.clicked() {
            cx.act(Action::ToggleTool(key));
        }
        widgets::fold(ui, id.with("steps"), openness, |ui| {
            let margin = Margin {
                left: INSET as i8,
                right: 8,
                top: 4,
                bottom: 4,
            };
            Frame::new().inner_margin(margin).show(ui, |ui| {
                ScrollArea::vertical()
                    .max_height(TALLEST)
                    .auto_shrink([false, true])
                    .show(ui, |ui| steps(ui, &answer.blocks));
            });
        });
    });
}

fn how_long(blocks: &[Block]) -> Option<(usize, u64)> {
    let thoughts = blocks.iter().enumerate();
    let mut thoughts = thoughts.filter_map(|(i, block)| match block {
        Block::Thoughts(thoughts) => Some((i, u64::from(thoughts.seconds.unwrap_or(1)))),
        _ => None,
    });
    let (first, seconds) = thoughts.next()?;
    Some((first, seconds + thoughts.map(|(_, more)| more).sum::<u64>()))
}

#[cfg(test)]
mod tests {
    use common::Thoughts;

    use super::*;

    #[test]
    fn the_time_of_every_thought_is_added_up() {
        let thought = |seconds| {
            Block::Thoughts(Thoughts {
                text: "Hm".into(),
                seconds,
            })
        };
        let text = Block::Text("Hi".into());
        assert_eq!(how_long(std::slice::from_ref(&text)), None);
        let blocks = [text, thought(Some(4)), thought(Some(7)), thought(None)];
        assert_eq!(how_long(&blocks), Some((1, 12)));
    }
}
