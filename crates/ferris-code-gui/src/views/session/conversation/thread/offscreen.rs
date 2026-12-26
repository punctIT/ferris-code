use eframe::egui::{Id, Rangef, Rect, Ui, UiBuilder, vec2};

use common::{Block, Message};

use crate::ui::text::selection;

pub struct Offscreen {
    near: Rangef,
    everything: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Known {
    width: f32,
    scale: f32,
    mark: usize,
    height: f32,
}

impl Offscreen {
    pub fn new(ui: &Ui) -> Self {
        let seen = ui.clip_rect().y_range();
        Self {
            near: seen.expand(seen.span()),
            everything: selection::is_held(ui.ctx()),
        }
    }

    pub fn show(
        &self,
        ui: &mut Ui,
        id: Id,
        mark: Option<usize>,
        draw: impl FnOnce(&mut Ui),
    ) -> Rect {
        let shown = ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
            let place = id.with("height");
            let top = ui.cursor().top();
            let (width, scale) = (ui.available_width(), ui.pixels_per_point());
            let known = ui.data(|data| data.get_temp::<Known>(place));
            if let Some(known) = known
                && !self.everything
                && mark == Some(known.mark)
                && (known.width, known.scale) == (width, scale)
                && !self.near.intersects(Rangef::new(top, top + known.height))
            {
                ui.allocate_space(vec2(width, known.height));
                return;
            }
            draw(ui);
            let now = Known {
                width,
                scale,
                mark: mark.unwrap_or_default(),
                height: ui.min_rect().height(),
            };
            if known != Some(now) {
                ui.data_mut(|data| data.insert_temp(place, now));
            }
        });
        shown.response.rect
    }
}

pub fn mark_of(message: &Message, others: usize) -> usize {
    let size = |block: &Block| match block {
        Block::Text(text) => text.len(),
        Block::Code { code, .. } => code.len(),
        Block::Thoughts(thoughts) => thoughts.text.len(),
        Block::Tool(call) => call.status as usize + call.note.as_ref().map_or(0, String::len),
        Block::Tasks(tasks) => tasks.len(),
        Block::Notice(notice) => notice.text.len(),
        Block::Letter(letter) => letter.text.len(),
        Block::Picture(_) | Block::Agent(_) => 1,
    };
    let sizes = message.blocks.iter().map(size);
    sizes.fold(others, |mark, size| {
        mark.wrapping_mul(31).wrapping_add(size + 1)
    })
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, RawInput, Rect, ScrollArea, Sense};

    use super::*;

    fn drawn(ctx: &Context, changed: Option<usize>) -> (Vec<usize>, f32) {
        let mut drawn = Vec::new();
        let mut height = 0.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Default::default(), vec2(400.0, 300.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let shown = ScrollArea::vertical().show(ui, |ui| {
                let offscreen = Offscreen::new(ui);
                for i in 0..50 {
                    let mark = usize::from(changed == Some(i));
                    offscreen.show(ui, Id::unique(i), Some(mark), |ui| {
                        drawn.push(i);
                        ui.allocate_exact_size(vec2(200.0, 100.0), Sense::hover());
                    });
                }
            });
            height = shown.content_size.y;
        });
        output.textures_delta.clear();
        (drawn, height)
    }

    #[test]
    fn what_is_far_from_the_screen_only_keeps_its_place() {
        let ctx = Context::default();
        let (all, height) = drawn(&ctx, None);
        assert_eq!(all.len(), 50);
        let (near, same) = drawn(&ctx, None);
        assert!((3..=7).contains(&near.len()) && near[0] == 0, "{near:?}");
        assert_eq!(height, same);
        let (near, same) = drawn(&ctx, Some(40));
        assert_eq!((near.last(), same), (Some(&40), height));
        assert_eq!(drawn(&ctx, Some(40)).0.last(), near.iter().rev().nth(1));
    }
}
