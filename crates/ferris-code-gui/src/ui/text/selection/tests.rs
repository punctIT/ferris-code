use eframe::egui::{
    Context, Event, Id, Key, Label, Modifiers, OutputCommand, PointerButton, Pos2, RawInput, Rect,
    ScrollArea, Ui, pos2, vec2,
};

use crate::ui::text::selection::zone::scroll_speed;
use crate::ui::text::selection::{is_held, label, menu, offer, zone};

const LINE: f32 = 30.0;

struct Page {
    ctx: Context,
    time: f64,
    copied: Vec<String>,
}

impl Page {
    fn new() -> Self {
        let mut page = Self {
            ctx: Context::default(),
            time: 0.0,
            copied: Vec::new(),
        };
        page.frame(Vec::new());
        page.frame(Vec::new());
        page
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 300.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            column(ui, "left", 0.0);
            column(ui, "right", 300.0);
        });
        output.textures_delta.clear();
        let commands = output.platform_output.commands.into_iter();
        self.copied
            .extend(commands.filter_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text),
                _ => None,
            }));
    }

    fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }

    fn pull(&mut self, from: Pos2, to: Pos2) {
        self.button(from, PointerButton::Primary, true);
        self.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))]);
        self.frame(vec![Event::PointerMoved(to)]);
        self.button(to, PointerButton::Primary, false);
        self.frame(Vec::new());
    }

    fn copy(&mut self) -> Option<String> {
        self.copied.clear();
        self.frame(vec![Event::Copy]);
        self.copied.pop()
    }

    fn scroll(&mut self, lines: f32) {
        self.frame(vec![Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -lines * LINE),
            phase: eframe::egui::TouchPhase::Move,
            source: eframe::egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        }]);
        for _ in 0..20 {
            self.frame(Vec::new());
        }
    }
}

fn column(ui: &mut Ui, name: &'static str, left: f32) {
    let place = Rect::from_min_size(pos2(left, 0.0), vec2(280.0, 300.0));
    let mut ui = ui.new_child(eframe::egui::UiBuilder::new().id_salt(name).max_rect(place));
    ScrollArea::vertical()
        .id_salt(name)
        .auto_shrink([false, false])
        .show(&mut ui, |ui| {
            zone(ui, Id::unique(name), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for i in 0..40 {
                    ui.allocate_ui(vec2(280.0, LINE), |ui| {
                        ui.set_min_height(LINE);
                        let shown = label(ui, Label::new(format!("{name} {i}")));
                        offer(ui, shown.rect, "Copy line", || format!("line {i}"));
                    });
                }
            });
        });
}

fn line(i: usize) -> Pos2 {
    pos2(1.0, LINE * i as f32 + 8.0)
}

#[test]
fn a_selection_stays_when_it_is_scrolled_away() {
    let mut page = Page::new();
    page.pull(line(1), line(3) + vec2(200.0, 0.0));
    let words = page.copy().unwrap();
    assert!(
        words.starts_with("left 1") && words.ends_with("left 3"),
        "{words:?}"
    );
    page.scroll(20.0);
    assert!(is_held(&page.ctx));
    assert_eq!(page.copy(), Some(words));
}

#[test]
fn a_selection_never_spills_into_the_next_panel() {
    let mut page = Page::new();
    page.pull(line(1), line(2) + vec2(330.0, 0.0));
    let words = page.copy().unwrap();
    assert!(
        words.starts_with("left 1") && !words.contains("right"),
        "{words:?}"
    );
}

#[test]
fn pulling_past_the_edge_scrolls_and_selects_only_what_was_seen() {
    let mut page = Page::new();
    page.button(line(8), PointerButton::Primary, true);
    page.frame(vec![Event::PointerMoved(line(9))]);
    for _ in 0..12 {
        page.frame(vec![Event::PointerMoved(pos2(20.0, 330.0))]);
    }
    page.button(pos2(20.0, 330.0), PointerButton::Primary, false);
    page.frame(Vec::new());
    let words = page.copy().unwrap();
    assert!(words.starts_with("left 8"), "{words:?}");
    assert!(
        words.contains("left 11") && !words.contains("left 30"),
        "{words:?}"
    );
}

#[test]
fn the_right_button_offers_to_copy_and_keeps_the_selection() {
    let mut page = Page::new();
    page.pull(line(1), line(1) + vec2(200.0, 0.0));
    page.copied.clear();
    page.button(line(4), PointerButton::Secondary, true);
    page.button(line(4), PointerButton::Secondary, false);
    let asked = menu(&page.ctx).unwrap();
    assert_eq!(asked.selected.as_deref(), Some("left 1"));
    assert_eq!(asked.offers, [("Copy line", "line 4".to_owned())]);
    assert!(page.copied.is_empty());
    assert_eq!(page.copy().as_deref(), Some("left 1"));
}

#[test]
fn many_lines_are_offered_together() {
    let mut page = Page::new();
    page.pull(line(6), line(7));
    page.pull(line(1), line(3) + vec2(200.0, 0.0));
    let words = page.copy();
    page.button(line(1), PointerButton::Secondary, true);
    page.button(line(1), PointerButton::Secondary, false);
    page.frame(Vec::new());
    assert_eq!(menu(&page.ctx).unwrap().selected, words);
}

#[test]
fn a_click_alone_selects_nothing() {
    let mut page = Page::new();
    page.pull(line(2), line(2));
    assert!(!is_held(&page.ctx));
    page.button(line(2), PointerButton::Secondary, true);
    page.frame(Vec::new());
    assert_eq!(menu(&page.ctx).unwrap().selected, None);
    page.pull(line(2), line(2) + vec2(200.0, 0.0));
    assert!(is_held(&page.ctx));
    page.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    page.frame(Vec::new());
    assert!(!is_held(&page.ctx));
}

#[test]
fn the_further_the_pointer_the_faster_it_scrolls() {
    let area = Rect::from_min_max(pos2(0.0, 100.0), pos2(10.0, 200.0));
    assert_eq!(scroll_speed(area, 150.0), 0.0);
    assert!(scroll_speed(area, 90.0) < 0.0);
    assert!(scroll_speed(area, 220.0) > scroll_speed(area, 205.0));
    assert_eq!(scroll_speed(area, 9000.0), scroll_speed(area, 900.0));
}
