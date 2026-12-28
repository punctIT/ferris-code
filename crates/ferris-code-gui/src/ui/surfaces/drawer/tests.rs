use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, vec2};

use super::*;

struct Play {
    ctx: Context,
    edge: Edge,
    width: f32,
    open: bool,
    scrolling: bool,
    time: f64,
}

impl Play {
    fn new(edge: Edge) -> Self {
        let mut play = Self {
            ctx: Context::default(),
            edge,
            width: 300.0,
            open: true,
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
            let mut panel = ui.ctx().content_rect();
            match self.edge {
                Edge::Left => panel.max.x = self.width,
                Edge::Right => panel.min.x = panel.max.x - self.width,
            }
            let scrollbar = Rect::from_x_y_ranges(693.0..=699.0, 0.0..=600.0);
            let scrollbar = ui.interact(scrollbar, Id::unique("bar"), Sense::drag());
            self.scrolling = scrollbar.dragged();
            if !self.open && !handle.is_held(ui) {
                return;
            }
            if let Some(pull) = handle.show(ui, panel, self.open) {
                self.width = pull.width;
                self.open = pull.open;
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
            (-190.0, 200.0),
        ] {
            play.point(grip + outward * moved);
            assert_eq!((play.width, play.open), (width, true), "{moved}");
        }
        play.press(grip, false);
        play.point(500.0);
        assert_eq!(play.width, 200.0);
    }
}

#[test]
fn a_panel_pulled_very_narrow_closes_and_keeps_its_width_for_later() {
    for (edge, grip, outward) in [(Edge::Left, 298.0, 1.0), (Edge::Right, 702.0, -1.0)] {
        let mut play = Play::new(edge);
        play.point(grip);
        play.press(grip, true);
        play.point(grip - outward * 150.0);
        assert_eq!((play.width, play.open), (200.0, true));
        play.point(grip - outward * 210.0);
        assert_eq!((play.width, play.open), (300.0, false));
        play.point(grip - outward * 60.0);
        assert_eq!((play.width, play.open), (240.0, true));
        play.point(grip - outward * 260.0);
        play.press(grip - outward * 260.0, false);
        play.point(grip);
        assert_eq!((play.width, play.open), (300.0, false));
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
