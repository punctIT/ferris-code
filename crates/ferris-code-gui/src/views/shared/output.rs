use eframe::egui::{
    self, Align2, Color32, CursorIcon, Id, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, vec2,
};

use common::{Diff, DiffLine, DiffLineKind};

use crate::ui::text::syntax;
use crate::ui::theme::{self, color};

const INSET: f32 = 26.0;
const LINE: f32 = 21.0;
const LAST_LINES: usize = 14;

fn output_box(ui: &mut Ui, height: f32, paint: impl FnOnce(&egui::Painter, Rect)) {
    let (outer, _) = ui.allocate_exact_size(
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
    let clip = rect.shrink(1.0).intersect(p.clip_rect());
    paint(&p.with_clip_rect(clip), rect);
}

pub(in crate::views) fn diff_box(ui: &mut Ui, diff: &Diff, lang: &str) {
    output_box(ui, diff_height(diff), |p, rect| {
        paint_diff(p, rect, diff, lang);
    });
}

pub(in crate::views) fn diff_rows(ui: &mut Ui, diff: &Diff, lang: &str) {
    let size = vec2(ui.available_width(), diff_height(diff));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    paint_diff(ui.painter(), rect, diff, lang);
}

fn diff_height(diff: &Diff) -> f32 {
    12.0 + LINE * diff.lines.len() as f32
}

fn paint_diff(p: &egui::Painter, rect: Rect, diff: &Diff, lang: &str) {
    let spans = syntax::lines(lang, diff.lines.iter().map(|l| l.text.as_str()));
    let most = diff.lines.iter().map(|l| l.number).max().unwrap_or(0);
    let digits = p.layout_no_wrap(most.to_string(), theme::mono(12.5), color::muted());
    let code = rect.left() + 14.0 + digits.size().x.max(16.0) + 14.0;
    for (i, line) in diff.lines.iter().enumerate() {
        let top = rect.top() + 6.0 + LINE * i as f32;
        let row = Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), LINE));
        if !p.clip_rect().intersects(row) {
            continue;
        }
        if line.kind == DiffLineKind::Gap {
            paint_gap(p, row, code, line);
            continue;
        }
        let (bg, fg, gutter) = match line.kind {
            DiffLineKind::Added => (
                color::diff_add_bg(),
                color::diff_add_text(),
                color::diff_add_gutter(),
            ),
            DiffLineKind::Removed => (
                color::diff_del_bg(),
                color::diff_del_text(),
                color::diff_del_gutter(),
            ),
            DiffLineKind::Context | DiffLineKind::Gap => {
                (Color32::TRANSPARENT, color::secondary(), color::muted())
            }
        };
        p.rect_filled(row, 0, bg);
        p.text(
            Pos2::new(code - 14.0, row.center().y),
            Align2::RIGHT_CENTER,
            line.number,
            theme::mono(12.5),
            gutter,
        );
        let fade = if line.kind == DiffLineKind::Removed {
            0.7
        } else {
            1.0
        };
        let line_spans = spans.get(i).map_or(&[][..], |s| s);
        let galley = p.layout_job(syntax::line_job(&line.text, line_spans, 12.5, fade));
        let y = row.center().y - galley.size().y / 2.0;
        p.galley(Pos2::new(code, y), galley, fg);
    }
}

fn paint_gap(p: &egui::Painter, row: Rect, code: f32, line: &DiffLine) {
    let stroke = Stroke::new(1.0, color::border());
    let text = if line.text.is_empty() {
        "⋯"
    } else {
        &line.text
    };
    let text = p.layout_no_wrap(text.to_owned(), theme::mono(12.0), color::muted());
    let after = code + text.size().x + 12.0;
    p.hline(after..=row.right(), row.center().y, stroke);
    let top = row.center().y - text.size().y / 2.0;
    p.galley(Pos2::new(code, top), text, color::muted());
}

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

pub(in crate::views) fn terminal_box(ui: &mut Ui, id: Id, lines: &[String]) {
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
    output_box(ui, height, |p, rect| {
        let row = |i: usize| {
            let top = rect.top() + 8.0 + LINE * i as f32;
            Rect::from_min_size(Pos2::new(rect.left(), top), vec2(rect.width(), LINE))
        };
        if more > 0 {
            toggle = Some(row(0));
        }
        for (i, line) in shown.iter().enumerate() {
            let row = row(i + more);
            if p.clip_rect().intersects(row) {
                terminal_line(p, Pos2::new(rect.left() + 14.0, row.center().y), line);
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
}

fn is_bad(line: &str) -> bool {
    BAD.iter().any(|word| line.starts_with(word)) || line.contains("FAILED")
}

pub(in crate::views) fn terminal_line(p: &egui::Painter, at: Pos2, line: &str) {
    let trimmed = line.trim_start();
    let verb = GOOD.iter().find(|word| trimmed.starts_with(*word));
    let (prefix, prefix_color) = if let Some(v) = verb {
        (
            &line[..line.len() - trimmed.len() + v.len()],
            color::green(),
        )
    } else if trimmed.starts_with("test result:") {
        (
            &line[..line.len() - trimmed.len() + "test result:".len()],
            color::muted(),
        )
    } else if is_bad(trimmed) {
        (line, color::red())
    } else {
        ("", color::secondary())
    };
    let g = p.layout_no_wrap(prefix.to_owned(), theme::mono(12.5), prefix_color);
    let w = g.size().x;
    let h = g.size().y;
    p.galley(Pos2::new(at.x, at.y - h / 2.0), g, prefix_color);
    p.text(
        Pos2::new(at.x + w, at.y),
        Align2::LEFT_CENTER,
        &line[prefix.len()..],
        theme::mono(12.5),
        color::secondary(),
    );
}

pub(in crate::views) fn text_box(ui: &mut Ui, lines: &[String]) {
    let inside = ui.available_width() - INSET - 28.0;
    let text = ui.painter().layout(
        lines.join("\n"),
        theme::mono(12.5),
        color::secondary(),
        inside,
    );
    output_box(ui, text.size().y + 20.0, |p, rect| {
        p.galley(rect.min + Vec2::new(14.0, 10.0), text, color::secondary());
    });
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
