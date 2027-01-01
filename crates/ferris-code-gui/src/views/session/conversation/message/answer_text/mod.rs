mod code_block;
mod line;
mod list;
mod table;

pub use code_block::code_block;

use eframe::egui::Ui;

use crate::ui::text::markdown::{self, Line, Piece};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::message::answer_text::line::{Look, SIZE, written};
use crate::views::session::conversation::message::answer_text::list::{bullets, quote};
use crate::views::session::conversation::message::answer_text::table::table;

pub fn answer_text(ui: &mut Ui, cx: &mut ViewContext<'_>, text: &str) {
    if text.is_empty() {
        return;
    }
    let read = markdown::read(ui.ctx(), text);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 14.0;
        pieces(ui, cx, &read);
    });
}

fn pieces(ui: &mut Ui, cx: &mut ViewContext<'_>, list: &[Piece]) {
    for (i, part) in list.iter().enumerate() {
        piece(ui, cx, i, part);
    }
}

pub fn piece(ui: &mut Ui, cx: &mut ViewContext<'_>, i: usize, piece: &Piece) {
    ui.push_id(i, |ui| match piece {
        Piece::Paragraph(line) => written(ui, cx, line, Look::BODY),
        Piece::Heading(level, line) => heading(ui, cx, *level, line, i == 0),
        Piece::Code { lang, code } => code_block(ui, cx, lang, code),
        Piece::Quote(inside) => quote(ui, cx, inside),
        Piece::List { first, items } => bullets(ui, cx, *first, items),
        Piece::Table(rows) => table(ui, cx, rows),
        Piece::Rule => widgets::divider(ui, 6.0),
    });
}

fn heading(ui: &mut Ui, cx: &mut ViewContext<'_>, level: u8, line: &Line, first: bool) {
    let size = match level {
        1 => 20.0,
        2 => 18.0,
        3 => 16.5,
        _ => SIZE,
    };
    if !first {
        ui.add_space(6.0);
    }
    let look = Look {
        size,
        line_height: 1.4,
        bold: true,
    };
    written(ui, cx, line, look);
}
