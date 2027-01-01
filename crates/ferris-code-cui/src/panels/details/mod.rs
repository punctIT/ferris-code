mod running;
mod spent;
mod work;

use crate::desk::{Action, Desk};
use crate::look::{bold, colors, ink};
use crate::text::width::width_of;
use crate::text::{Row, Run};

pub use running::state_of_a_server;
pub use spent::tokens;

pub struct Section {
    name: &'static str,
    summary: String,
    rows: Vec<Row>,
}

impl Section {
    fn new(name: &'static str, summary: String, rows: Vec<Row>) -> Self {
        Self {
            name,
            summary,
            rows,
        }
    }

    fn empty(name: &'static str) -> Self {
        Self::new(name, "none".to_owned(), Vec::new())
    }
}

pub fn rows(desk: &Desk, width: usize) -> Vec<Row> {
    let Some(open) = desk.open() else {
        return Vec::new();
    };
    let sections = [
        spent::context(desk, open, width),
        work::tasks(open, width),
        work::agents(open, width),
        work::changes(open, width),
        running::processes(desk, open, width),
        running::servers(desk, width),
    ];
    let mut rows = Vec::new();
    for section in sections {
        rows.push(Row::default());
        let is_folded = desk.is_folded(section.name);
        rows.push(heading(
            section.name,
            quiet(section.summary),
            is_folded,
            width,
        ));
        if !is_folded {
            rows.extend(section.rows);
        }
    }
    rows
}

fn heading(name: &str, summary: Vec<Run>, is_folded: bool, width: usize) -> Row {
    let p = colors();
    let sign = if is_folded { " ▸" } else { "" };
    let mut row = Row::new(vec![
        Run::new(name, bold(p.strong)),
        Run::new(sign, ink(p.muted)),
    ]);
    let taken: usize = summary.iter().map(|run| width_of(&run.text)).sum();
    if row.width() + taken < width {
        row.put_at_end(summary, width);
    }
    row.doing(Action::Fold(name.to_owned()))
}

fn quiet(words: String) -> Vec<Run> {
    vec![Run::new(words, ink(colors().muted))]
}

fn all(words: String) -> Row {
    Row::of(words, ink(colors().accent_text))
}
