use eframe::egui::style::ScrollAnimation;
use eframe::egui::{Context, Id, LayerId, Pos2, Rect, Ui, vec2};

use crate::ui::text::selection::{Selection, has_selection, with};

const SCROLL_PER_POINT: f32 = 9.0;
const FASTEST_SCROLL: f32 = 1600.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct Zone {
    pub id: Id,
    pub layer: LayerId,
    pub area: Rect,
}

impl Selection {
    pub(super) fn zone_at(&self, ctx: &Context, at: Pos2) -> Option<Id> {
        let layer = ctx.layer_id_at(at).unwrap_or_else(LayerId::background);
        let here = |zone: &&Zone| zone.layer == layer && zone.area.contains(at);
        self.zones.iter().find(here).map(|zone| zone.id)
    }
}

pub fn zone<R>(ui: &mut Ui, id: Id, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let layer = ui.layer_id();
    let outer = with(ui.ctx(), |selection| selection.current.replace(id));
    let drawn = draw(ui);
    let across = ui.max_rect().union(ui.min_rect()).x_range();
    let clip = ui.clip_rect();
    let area = Rect::from_x_y_ranges(clip.x_range().intersection(across), clip.y_range());
    let began_here = with(ui.ctx(), |selection| {
        selection.drawn.push(Zone { id, layer, area });
        selection.current = outer;
        selection.began == Some(id)
    });
    if began_here {
        follow_the_pointer(ui, area);
    }
    drawn
}

pub(super) fn is_elsewhere(ctx: &Context) -> bool {
    let pulling = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
    pulling && with(ctx, |selection| selection.began != selection.current)
}

fn follow_the_pointer(ui: &Ui, area: Rect) {
    let ctx = ui.ctx();
    if !has_selection(ctx) {
        return;
    }
    let (pointer, secs) = ui.input(|i| {
        let pulled = i.pointer.primary_down().then(|| i.pointer.latest_pos());
        (pulled.flatten(), i.stable_dt.min(0.1))
    });
    let Some(pointer) = pointer else {
        return;
    };
    let speed = scroll_speed(area, pointer.y);
    if speed != 0.0 {
        let pull = vec2(0.0, -speed * secs);
        ui.scroll_with_delta_animation(pull, ScrollAnimation::none());
        ctx.request_repaint();
    }
}

pub(super) fn scroll_speed(area: Rect, y: f32) -> f32 {
    let past = y - y.clamp(area.top(), area.bottom());
    (past * SCROLL_PER_POINT).clamp(-FASTEST_SCROLL, FASTEST_SCROLL)
}
