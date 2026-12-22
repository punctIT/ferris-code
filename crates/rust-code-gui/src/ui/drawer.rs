use std::ops::RangeInclusive;

use eframe::egui::{
    Align, Color32, CursorIcon, Frame, Id, Layout, Panel, Rect, Role, Sense, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

use crate::ui::theme::color;

const GRAB_INSIDE: f32 = 6.0;
const GRAB_OUTSIDE: f32 = 2.0;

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

pub struct Handle {
    pub label: &'static str,
    pub edge: Edge,
    pub usual: f32,
    pub limits: RangeInclusive<f32>,
}

impl Handle {
    pub fn show(&self, ui: &mut Ui, panel: Rect) -> Option<f32> {
        let (border, reach) = match self.edge {
            Edge::Left => (panel.right(), -GRAB_INSIDE..=GRAB_OUTSIDE),
            Edge::Right => (panel.left(), -GRAB_OUTSIDE..=GRAB_INSIDE),
        };
        let area = Rect::from_x_y_ranges(
            border + reach.start()..=border + reach.end(),
            panel.y_range(),
        );
        let id = Id::unique(self.label);
        let resp = ui.interact(area, id, Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, self.label));

        let active = resp.hovered() || resp.dragged();
        if active {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        let glow = if resp.dragged() { 0.9 } else { 0.5 };
        let glow = glow * ui.ctx().animate_bool(id.with("glow"), active);
        if glow > 0.0 {
            let line = Rect::from_x_y_ranges(border - 1.0..=border + 1.0, panel.y_range());
            ui.painter()
                .rect_filled(line, 1, color::accent().gamma_multiply(glow));
        }

        if resp.double_clicked() {
            return Some(self.clamped(self.usual));
        }
        let grip = id.with("grip");
        if resp.drag_started()
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            ui.data_mut(|d| d.insert_temp(grip, border - start.x));
        }
        if !resp.dragged() {
            return None;
        }
        let pointer = resp.interact_pointer_pos()?;
        let border = pointer.x + ui.data(|d| d.get_temp(grip)).unwrap_or(0.0);
        Some(self.clamped(match self.edge {
            Edge::Left => border - panel.left(),
            Edge::Right => panel.right() - border,
        }))
    }

    fn clamped(&self, width: f32) -> f32 {
        width.clamp(*self.limits.start(), *self.limits.end())
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput};

    use super::*;

    struct Play {
        ctx: Context,
        edge: Edge,
        width: f32,
        scrolling: bool,
        time: f64,
    }

    impl Play {
        fn new(edge: Edge) -> Self {
            let mut play = Self {
                ctx: Context::default(),
                edge,
                width: 300.0,
                scrolling: false,
                time: 0.0,
            };
            play.frame(vec![]);
            play
        }

        fn frame(&mut self, events: Vec<Event>) {
            self.time += 0.02;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let ctx = self.ctx.clone();
            let mut out = ctx.run_ui(input, |ui| {
                let handle = Handle {
                    label: "panel",
                    edge: self.edge,
                    usual: 280.0,
                    limits: 200.0..=400.0,
                };
                let panel = strip(ui.ctx().content_rect(), self.edge, self.width);
                let scrollbar = Rect::from_x_y_ranges(693.0..=699.0, 0.0..=600.0);
                let scrollbar = ui.interact(scrollbar, Id::unique("bar"), Sense::drag());
                self.scrolling = scrollbar.dragged();
                if let Some(width) = handle.show(ui, panel) {
                    self.width = width;
                }
            });
            out.textures_delta.clear();
        }

        fn point(&mut self, x: f32) {
            self.frame(vec![Event::PointerMoved(pos2(x, 300.0))]);
        }

        fn press(&mut self, x: f32, pressed: bool) {
            self.frame(vec![Event::PointerButton {
                pos: pos2(x, 300.0),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    #[test]
    fn a_panel_follows_the_pointer_within_its_limits() {
        for (edge, grip, outward) in [(Edge::Left, 298.0, 1.0), (Edge::Right, 702.0, -1.0)] {
            let mut play = Play::new(edge);
            play.point(grip);
            play.press(grip, true);
            for (moved, width) in [
                (50.0, 350.0),
                (300.0, 400.0),
                (50.0, 350.0),
                (-250.0, 200.0),
            ] {
                play.point(grip + outward * moved);
                assert_eq!(play.width, width, "{moved}");
            }
            play.press(grip, false);
            play.point(500.0);
            assert_eq!(play.width, 200.0);
        }
    }

    #[test]
    fn a_double_click_brings_the_usual_width_back() {
        let mut play = Play::new(Edge::Left);
        play.point(298.0);
        for pressed in [true, false, true, false] {
            play.press(298.0, pressed);
        }
        assert_eq!(play.width, 280.0);
    }

    #[test]
    fn the_handle_leaves_the_neighbours_scrollbar_alone() {
        let mut play = Play::new(Edge::Right);
        play.point(696.0);
        play.press(696.0, true);
        play.point(600.0);
        assert!(play.scrolling);
        assert_eq!(play.width, 300.0);
    }
}
