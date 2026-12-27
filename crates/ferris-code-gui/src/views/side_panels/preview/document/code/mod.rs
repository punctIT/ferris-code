mod line_note;
mod plus;

pub use line_note::line_note_input;

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{Align2, Id, Rect, ScrollArea, Ui, pos2, vec2};

use common::{SessionId, SessionKind};

use crate::state::store::OpenSession;
use crate::state::{Action, LineNotes};
use crate::ui::text::selection;
use crate::ui::text::syntax::{self, Span};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::side_panels::preview::ROW;
use crate::views::side_panels::preview::document::code::line_note::line_note;
use crate::views::side_panels::preview::document::code::plus::{Plus, Pressed, plus};

const SIZE: f32 = 12.5;
const ROOM_FOR_PLUS: f32 = 26.0;
const ABOVE: f32 = 6.0;
const MARKED: f32 = 0.12;

pub(super) struct Shown<'a> {
    session: SessionId,
    path: &'a str,
    version: u64,
    takes_notes: bool,
}

impl<'a> Shown<'a> {
    pub fn of(open: &OpenSession, path: &'a str, version: u64) -> Self {
        Self {
            session: open.summary.id,
            path,
            version,
            takes_notes: open.summary.kind == SessionKind::Code,
        }
    }
}

struct Lines<'a> {
    zone: Id,
    texts: &'a [&'a str],
    spans: &'a [Arc<[Span]>],
    gutter: f32,
    whole: f32,
}

pub(super) fn code<'a, I>(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    shown: &Shown<'_>,
    lang: &str,
    lines: I,
) where
    I: Iterator<Item = &'a str> + Clone,
{
    let digit = ui
        .painter()
        .layout_no_wrap("0".into(), theme::mono(SIZE), color::text());
    let digit = digit.size().x;
    let texts: Vec<&str> = lines.clone().collect();
    let gutter = ROOM_FOR_PLUS + texts.len().max(1).to_string().len() as f32 * digit + 10.0;
    let longest = texts.iter().map(|line| line.chars().count()).max();
    let spans = syntax::lines(lang, lines);
    let lines = Lines {
        zone: Id::unique(("file", shown.path)),
        texts: &texts,
        spans: &spans,
        gutter,
        whole: gutter + 8.0 + longest.unwrap_or(0) as f32 * digit + 24.0,
    };
    let key = (shown.session, shown.path.to_owned());
    let mut none = LineNotes::default();
    let online = cx.store.online();
    let with_enter = cx.state.prefs.send_with_enter;
    let notes = match shown.takes_notes {
        true => cx.state.preview.notes.entry(key).or_default(),
        false => &mut none,
    };
    notes.follow(lines.texts);
    let mut sends = false;

    ScrollArea::both()
        .id_salt(("preview-file", shown.path))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            selection::zone(ui, lines.zone, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(ABOVE);
                let count = lines.texts.len();
                let after = notes.open.as_ref().map(|note| *note.lines().end() + 1);
                let is_pulled = ui.ctx().is_being_dragged(plus::id(lines.zone));
                let split = after.filter(|after| *after <= count && !is_pulled);
                let Some(split) = split else {
                    lines.show(ui, shown, notes, 0..count);
                    return;
                };
                lines.show(ui, shown, notes, 0..split);
                let input = line_note_input(shown.session, shown.path);
                sends = line_note(ui, notes, input, lines.gutter, online, with_enter);
                lines.show(ui, shown, notes, split..count);
            });
        });
    if sends {
        cx.act(Action::SendLineNote {
            path: shown.path.to_owned(),
            version: shown.version,
        });
    }
}

impl Lines<'_> {
    fn show(&self, ui: &mut Ui, shown: &Shown<'_>, notes: &mut LineNotes, range: Range<usize>) {
        let size = vec2(ui.available_width().floor().max(self.whole), ROW);
        let first = range.start;
        let top = ui.cursor().top();
        selection::rows(ui, range.len(), size, |ui, i, rect| {
            let i = first + i;
            self.line(ui, notes, i, rect);
            if !shown.takes_notes {
                return;
            }
            let place = Plus {
                zone: self.zone,
                line: i,
                was_sent: notes.was_sent(shown.version, i),
                says_what_it_does: notes.open.is_none(),
            };
            match plus(ui, rect, self.gutter, place) {
                Some(Pressed::Here) => match &notes.open {
                    Some(note) if note.lines() == (i..=i) => notes.open = None,
                    _ => notes.start(i, self.texts),
                },
                Some(Pressed::Pulled { started, y }) => {
                    if started {
                        notes.start(i, self.texts);
                    }
                    let row = ((y - top) / ROW).floor().max(0.0) as usize;
                    notes.reach(first + row, self.texts);
                }
                None => {}
            }
        });
    }

    fn line(&self, ui: &mut Ui, notes: &LineNotes, i: usize, rect: Rect) {
        let middle = rect.center().y;
        let is_marked = notes.open.as_ref().map(|note| note.lines().contains(&i));
        let is_marked = is_marked.unwrap_or(false);
        if is_marked {
            let tint = color::accent().gamma_multiply(MARKED);
            ui.painter().rect_filled(rect, 0, tint);
        }
        ui.painter().text(
            pos2(rect.left() + self.gutter - 10.0, middle),
            Align2::RIGHT_CENTER,
            i + 1,
            theme::mono(SIZE),
            if is_marked {
                color::text()
            } else {
                color::disabled()
            },
        );
        let spans = self.spans.get(i).map_or(&[][..], |spans| &spans[..]);
        let line = syntax::line_job(self.texts[i], spans, SIZE, 1.0);
        let line = ui.painter().layout_job(line);
        let area = rect.with_min_x(rect.left() + self.gutter + 8.0);
        let at = pos2(area.left(), middle - line.size().y / 2.0);
        selection::words(ui, self.zone.with(i), area, at, line, color::code_text());
    }
}
