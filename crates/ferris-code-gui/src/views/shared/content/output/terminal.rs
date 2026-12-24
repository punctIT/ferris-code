use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Galley, Id, Pos2, Rect, Role, Sense, Ui, WidgetInfo, vec2,
};

use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::views::shared::content::output::{LINE, output_box};

const LAST_LINES: usize = 14;

const GOOD: &[&str] = &[
    "Checking",
    "Compiling",
    "Finished",
    "Running",
    "Fresh",
    "Updating",
    "Downloaded",
    "Successfully",
    "BUILD SUCCESS",
    "PASS",
    "ok ",
    "✓",
    "✔",
];

const BAD: &[&str] = &[
    "error",
    "Error",
    "ERROR",
    "npm ERR!",
    "npm error",
    "fatal:",
    "Traceback",
    "BUILD FAIL",
    "FAIL",
    "✗",
    "✕",
    "✖",
];

pub(in crate::views) fn terminal_box(ui: &mut Ui, id: Id, lines: &[String]) -> Rect {
    let whole = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
    let hidden = lines.len().saturating_sub(LAST_LINES);
    let (first, more) = if hidden == 0 {
        (0, 0)
    } else if whole {
        (0, 1)
    } else {
        (hidden, 1)
    };
    let shown = &lines[first..];
    let height = 16.0 + LINE * (shown.len() + more).max(1) as f32;
    let mut toggle = None;
    let area = output_box(ui, height, |ui, rect| {
        let row = |i: usize| {
            let top = rect.top() + 8.0 + LINE * i as f32;
            Rect::from_min_size(Pos2::new(rect.left(), top), vec2(rect.width(), LINE))
        };
        if more > 0 {
            toggle = Some(row(0));
        }
        for (i, line) in shown.iter().enumerate() {
            let row = row(i + more);
            if selection::is_needed(ui, row) {
                let id = id.with(("line", first + i));
                terminal_line(ui, id, row.with_min_x(rect.left() + 14.0), line);
            }
        }
    });
    if let Some(row) = toggle {
        let label = match (whole, hidden) {
            (true, _) => "Show only the end".to_owned(),
            (false, 1) => "1 earlier line".to_owned(),
            (false, hidden) => format!("{hidden} earlier lines"),
        };
        let click = ui.interact(row, id.with("toggle"), Sense::click());
        click.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        let tint = if click.hovered() {
            color::text()
        } else {
            color::muted()
        };
        ui.painter().text(
            Pos2::new(row.left() + 14.0, row.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::mono(12.0),
            tint,
        );
        if click.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            ui.data_mut(|data| data.insert_temp(id, !whole));
        }
    }
    area
}

fn is_bad(line: &str) -> bool {
    BAD.iter().any(|word| line.starts_with(word)) || line.contains("FAILED")
}

pub(in crate::views) fn terminal_line(ui: &mut Ui, id: Id, row: Rect, line: &str) {
    let galley = terminal_words(ui.painter(), line);
    let at = Pos2::new(row.left(), row.center().y - galley.size().y / 2.0);
    selection::words(ui, id, row, at, galley, color::secondary());
}

fn terminal_words(p: &egui::Painter, line: &str) -> Arc<Galley> {
    let (marked, tint) = marked_part(line);
    let mut job = LayoutJob::default();
    for (text, tint) in [
        (&line[..marked], tint),
        (&line[marked..], color::secondary()),
    ] {
        job.append(text, 0.0, TextFormat::simple(theme::mono(12.5), tint));
    }
    p.layout_job(job)
}

fn marked_part(line: &str) -> (usize, Color32) {
    const RESULT: &str = "test result:";
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if let Some(word) = GOOD.iter().find(|word| trimmed.starts_with(*word)) {
        (indent + word.len(), color::green())
    } else if trimmed.starts_with(RESULT) {
        (indent + RESULT.len(), color::muted())
    } else if is_bad(trimmed) {
        (line.len(), color::red())
    } else {
        (0, color::secondary())
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput, pos2};

    use super::*;

    #[test]
    fn a_long_output_shows_its_end_until_it_is_opened() {
        let ctx = Context::default();
        theme::install(&ctx);
        let lines: Vec<String> = (1..=20).map(|n| format!("line {n}")).collect();
        let frame = |events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 900.0))),
                events,
                ..Default::default()
            };
            let mut height = 0.0;
            let mut out = ctx.run_ui(input, |ui| {
                let top = ui.cursor().top();
                terminal_box(ui, Id::unique("output"), &lines);
                height = ui.min_rect().bottom() - top;
            });
            out.textures_delta.clear();
            height
        };
        let click = |at: Pos2| {
            let press = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(vec![Event::PointerMoved(at)]);
            frame(vec![press(true)]);
            frame(vec![press(false)]);
            frame(vec![])
        };
        let short = frame(vec![]);
        let long = click(pos2(120.0, 20.0));
        assert_eq!((long - short) / LINE, 6.0);
        assert_eq!(click(pos2(120.0, 20.0)), short);
        assert_eq!(click(pos2(120.0, 90.0)), short);
    }
}
