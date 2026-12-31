use common::{Item, Piece};

use crate::look::{colors, ink};
use crate::text::markdown::{Page, within, write_piece};
use crate::text::width::width_of;
use crate::text::{Row, Run};

pub fn write_list(first: Option<u64>, items: &[Item], width: usize, page: &mut Page) {
    let last = first.map(|first| first + items.len() as u64);
    let room = last.map_or(2, |last| last.to_string().len() + 2);
    for (i, item) in items.iter().enumerate() {
        if i > 0
            && items
                .iter()
                .any(|item| item.pieces.len() > 1 && !is_tight(item))
        {
            page.rows.push(Row::default());
        }
        let mark = mark(first.map(|first| first + i as u64), item.done);
        let space = " ".repeat(room.saturating_sub(width_of(&mark.text)));
        let mark = [mark, Run::new(space, ink(colors().text))];
        let rest = [Run::new(" ".repeat(room), ink(colors().text))];
        within(page, [&mark, &rest], true, |page| {
            for (i, piece) in item.pieces.iter().enumerate() {
                if i > 0 && !matches!(piece, Piece::List { .. }) {
                    page.rows.push(Row::default());
                }
                write_piece(piece, width.saturating_sub(room), page);
            }
            if item.pieces.is_empty() {
                page.rows.push(Row::default());
            }
        });
    }
}

fn is_tight(item: &Item) -> bool {
    let mut others = item.pieces.iter().skip(1);
    others.all(|piece| matches!(piece, Piece::List { .. }))
}

fn mark(number: Option<u64>, done: Option<bool>) -> Run {
    let p = colors();
    match (number, done) {
        (_, Some(true)) => Run::new("☑", ink(p.green)),
        (_, Some(false)) => Run::new("☐", ink(p.muted)),
        (Some(number), None) => Run::new(format!("{number}."), ink(p.accent_text)),
        (None, None) => Run::new("•", ink(p.accent_text)),
    }
}
