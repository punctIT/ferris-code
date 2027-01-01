mod code;
mod list;
mod table;
#[cfg(test)]
mod tests;

use appcui::graphics::{CharAttribute, CharFlags, Color};
use common::client::markdown::parse_in;
use common::{Line, Look, Piece};

use crate::desk::Action;
use crate::look::{bold, colors, ink};
use crate::text::wrapping::{Wrapped, wrap};
use crate::text::{Row, Run};

pub use code::{code_lines, code_rows};

#[derive(Default)]
pub struct Page {
    pub rows: Vec<Row>,
    pub is_waiting: bool,
}

pub fn read(text: &str, width: usize) -> Page {
    let mut page = Page::default();
    write_pieces(&parse_in(text, ""), width.max(8), &mut page);
    page
}

fn write_pieces(pieces: &[Piece], width: usize, page: &mut Page) {
    for (i, piece) in pieces.iter().enumerate() {
        if i > 0 {
            page.rows.push(Row::default());
        }
        write_piece(piece, width, page);
    }
}

fn write_piece(piece: &Piece, width: usize, page: &mut Page) {
    let p = colors();
    match piece {
        Piece::Paragraph(line) => page.rows.extend(rows_of(&runs(line, ink(p.text)), width)),
        Piece::Heading(level, line) => {
            let look = match level {
                1 => bold(p.accent_text),
                2 => bold(p.strong),
                _ => bold(p.text),
            };
            page.rows.extend(rows_of(&runs(line, look), width));
        }
        Piece::Code { lang, code } => {
            let (rows, is_waiting) = code_rows(lang, code, width);
            page.rows.extend(rows);
            page.is_waiting |= is_waiting;
        }
        Piece::Quote(pieces) => {
            let edge = [Run::new("▎ ", ink(p.input_border))];
            within(page, [&edge, &edge], false, |page| {
                write_pieces(pieces, width.saturating_sub(2), page);
            });
        }
        Piece::List { first, items } => list::write_list(*first, items, width, page),
        Piece::Table(table) => page.rows.extend(table::rows(table, width)),
        Piece::Rule => page.rows.push(Row::of("─".repeat(width), ink(p.border))),
    }
}

fn within(
    page: &mut Page,
    [first, rest]: [&[Run]; 2],
    is_text: bool,
    write: impl FnOnce(&mut Page),
) {
    let start = page.rows.len();
    write(page);
    for (i, row) in page.rows[start..].iter_mut().enumerate() {
        row.indent(if i == 0 { first } else { rest }, is_text);
    }
}

pub fn rows_of(runs: &[Run], width: usize) -> Vec<Row> {
    let row = |line: Wrapped| Row {
        goes_on: line.goes_on.then_some(" "),
        ..Row::new(line.runs)
    };
    wrap(runs, width).into_iter().map(row).collect()
}

fn runs(line: &Line, usual: CharAttribute) -> Vec<Run> {
    let run = |span: &common::Span| {
        let run = Run::new(span.text.replace('\t', "    "), look_of(&span.look, usual));
        match &span.look.link {
            Some(link) => run.doing(Action::OpenLink(link.clone())),
            None => run,
        }
    };
    line.iter().map(run).collect()
}

fn look_of(look: &Look, usual: CharAttribute) -> CharAttribute {
    let p = colors();
    let mut flags = usual.flags;
    let mut color = usual.foreground;
    if look.bold {
        flags |= CharFlags::Bold;
        color = p.strong;
    }
    if look.italic {
        flags |= CharFlags::Italic;
    }
    if look.struck {
        flags |= CharFlags::StrikeThrough;
        color = p.muted;
    }
    if look.code {
        color = p.inline_code;
    }
    if look.link.is_some() {
        flags |= CharFlags::Underline;
        color = if look.code { color } else { p.blue };
    }
    CharAttribute::new(color, Color::Transparent, flags)
}
