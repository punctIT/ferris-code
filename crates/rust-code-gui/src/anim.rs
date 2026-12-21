use eframe::egui::{
    Align, Color32, Context, Frame, Id, Layout, Panel, Rect, Ui, UiBuilder, emath::easing, pos2,
    vec2,
};

pub const PANEL_SECS: f32 = 0.22;

pub fn openness(ctx: &Context, id: Id, open: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { PANEL_SECS };
    ctx.animate_bool_with_time_and_easing(id, open, secs, easing::cubic_out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub struct Padding(pub f32, pub f32, pub f32, pub f32);

pub struct Drawer {
    pub id: &'static str,
    pub edge: Edge,
    pub width: f32,
    pub fill: Color32,
    pub padding: Padding,
}

impl Drawer {
    pub fn show(self, ui: &mut Ui, t: f32, add: impl FnOnce(&mut Ui)) -> Option<Rect> {
        if t <= 0.001 {
            return None;
        }
        let panel = match self.edge {
            Edge::Left => Panel::left(self.id),
            Edge::Right => Panel::right(self.id),
        };
        let resp = panel
            .exact_size(self.width * t)
            .resizable(false)
            .frame(Frame::new().fill(self.fill))
            .show(ui, |ui| {
                let shown = ui.max_rect();
                let left = match self.edge {
                    Edge::Left => shown.right() - self.width,
                    Edge::Right => shown.left(),
                };
                let Padding(l, r, top, bottom) = self.padding;
                let content = Rect::from_min_max(
                    pos2(left + l, shown.top() + top),
                    pos2(left + self.width - r, shown.bottom() - bottom),
                );
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(content)
                        .layout(Layout::top_down(Align::Min)),
                );
                child.set_clip_rect(shown.intersect(ui.clip_rect()));
                child.multiply_opacity((t * 1.4).min(1.0));
                add(&mut child);
            });
        Some(resp.response.rect)
    }
}

pub fn shown_width(width: f32, t: f32) -> f32 {
    if t <= 0.001 { 0.0 } else { width * t }
}

pub fn strip(outer: Rect, edge: Edge, w: f32) -> Rect {
    match edge {
        Edge::Left => Rect::from_min_size(outer.min, vec2(w, outer.height())),
        Edge::Right => Rect::from_min_size(
            pos2(outer.right() - w, outer.top()),
            vec2(w, outer.height()),
        ),
    }
}
