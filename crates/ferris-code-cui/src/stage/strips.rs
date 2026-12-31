use appcui::graphics::Surface;
use common::WaitingMessage;
use common::client::store::Link;

use crate::desk::{Action, Desk};
use crate::look::{bold, colors, ink};
use crate::stage::rows::words_of_an_agent;
use crate::text::width::{clean, cut, width_of};
use crate::text::{Row, Run};

const MOST_WAITING: usize = 3;
const PATIENCE: f64 = 5.0;

#[derive(Default)]
pub struct Strips {
    left: i32,
    rows: Vec<(i32, Row)>,
}

impl Strips {
    pub fn at_home(&mut self, desk: &Desk, width: usize) {
        *self = Self::default();
        let Some(note) = note(desk) else {
            return;
        };
        self.left = (width.saturating_sub(note.width()) / 2) as i32;
        self.rows.push((0, note));
    }

    pub fn in_session(
        &mut self,
        desk: &Desk,
        (left, width): (i32, usize),
        above: u32,
        taken: usize,
    ) -> (i32, u32) {
        *self = Self {
            left,
            rows: Vec::new(),
        };
        let inside = width;
        let mut top = 0;
        if let Some(back) = way_back(desk, inside) {
            self.rows.push((0, back));
            top = 2;
        }
        let mut bottom = above as i32;
        bottom -= 1;
        self.rows.push((bottom, status_row(desk, inside, taken)));
        let waiting = desk.talk().map_or(&[][..], |talk| &talk.waiting);
        for message in waiting.iter().rev().take(MOST_WAITING).rev() {
            bottom -= 1;
            self.rows.push((bottom, waiting_row(message, inside)));
        }
        (top, (bottom - 1 - top).max(0) as u32)
    }

    pub fn act_at(&self, x: i32, y: i32) -> Option<Action> {
        let (_, row) = self.rows.iter().find(|(place, _)| *place == y)?;
        let column = usize::try_from(x - self.left).ok()?;
        row.act_at(column).map(|act| (**act).clone())
    }

    pub fn paint(&self, surface: &mut Surface) {
        for (y, row) in &self.rows {
            row.paint(surface, self.left, *y, row.width() as u32);
        }
    }
}

fn status_row(desk: &Desk, width: usize, taken: usize) -> Row {
    let mut row = match desk.talk() {
        Some(_) => Row::default(),
        None => Row::of("Opening the session…", ink(colors().muted)),
    };
    let taken = taken.max(row.width());
    let note = note(desk).or_else(|| context(desk));
    if let Some(note) = note.filter(|note| note.width() + taken < width) {
        row.put_at_end(note.runs, width);
    }
    row
}

fn note(desk: &Desk) -> Option<Row> {
    let p = colors();
    let waited = desk.now() - desk.store.link_since;
    let link = match desk.store.link {
        Link::Online => None,
        Link::Searching if waited < PATIENCE => Some("Connecting…"),
        Link::Searching | Link::Lost => Some("Something went wrong. Trying again…"),
        Link::Incompatible => Some("Another version of the app is open. Close it, then try again."),
    };
    if let Some(link) = link {
        return Some(Row::of(link, ink(p.yellow)));
    }
    let (words, _) = desk.note.as_ref()?;
    desk.has_fresh_note()
        .then(|| Row::of(clean(words), ink(p.secondary)))
}

fn context(desk: &Desk) -> Option<Row> {
    let used = desk.talk()?.details.context_used;
    let shows = !desk.shows_details && used > 0.0;
    let text = format!("context {:.0}%", used * 100.0);
    shows.then(|| Row::of(text, ink(colors().muted)))
}

fn way_back(desk: &Desk, width: usize) -> Option<Row> {
    let p = colors();
    let side = desk.side?;
    let talk = desk.talk();
    let is_aside = desk.store.session(side).is_some_and(|side| side.aside);
    let title = talk.map_or("", |talk| talk.summary.title.as_str());
    let mut row = Row::new(vec![
        Run::new("← Back", ink(p.accent_text)).doing(Action::GoBack),
        Run::new("  ", ink(p.muted)),
        Run::new(cut(title, width.saturating_sub(36)), bold(p.strong)),
    ]);
    let agent = desk.open().and_then(|open| open.agent(side));
    let end = match agent {
        Some(agent) => {
            let (sign, state, tint) = words_of_an_agent(agent.state);
            Run::new(format!("{sign} {state}"), ink(tint))
        }
        None if is_aside => Run::new("on the side", ink(p.muted)),
        None => return Some(row),
    };
    row.put_at_end(vec![end], width);
    Some(row)
}

fn waiting_row(message: &WaitingMessage, width: usize) -> Row {
    let p = colors();
    let text = clean(message.text.lines().next().unwrap_or_default());
    let button = |words: &str, act| Run::new(words, ink(p.accent_text)).doing(act);
    let mut end = Vec::new();
    if !message.now {
        end.push(button("[ Send now ]", Action::SendWaiting(message.id)));
        end.push(Run::new(" ", ink(p.muted)));
    }
    end.push(button("[ × ]", Action::DropWaiting(message.id)));
    let taken: usize = end.iter().map(|run| width_of(&run.text)).sum();
    let sign = if message.now { "↑ " } else { "◷ " };
    let mut row = Row::new(vec![
        Run::new(sign, ink(p.yellow)),
        Run::new(
            cut(&text, width.saturating_sub(taken + 4)),
            ink(p.secondary),
        ),
    ]);
    row.put_at_end(end, width);
    row
}
