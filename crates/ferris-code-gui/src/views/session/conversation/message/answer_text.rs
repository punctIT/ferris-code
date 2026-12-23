use std::ops::Range;

use crate::ui::text::markdown::Alignment;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::text_selection::LabelSelectionState;
use eframe::egui::{
    self, Align, CornerRadius, CursorIcon, Frame, Label, Layout, Margin, Rect, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::text::markdown::{self, Item, Line, Piece, Table, is_address};
use crate::ui::text::syntax;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

const SIZE: f32 = 15.0;
const LINE: f32 = 1.65;
const INDENT: f32 = 26.0;
const CELL: Vec2 = vec2(12.0, 8.0);
const NARROWEST: f32 = 72.0;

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

#[derive(Clone, Copy)]
struct Look {
    size: f32,
    line_height: f32,
    bold: bool,
}

impl Look {
    const BODY: Self = Self {
        size: SIZE,
        line_height: LINE,
        bold: false,
    };

    fn cell(is_header: bool) -> Self {
        Self {
            size: 14.0,
            line_height: 1.5,
            bold: is_header,
        }
    }
}

const AROUND_CODE: i8 = 2;
const AROUND: f32 = 2.0;

fn job(line: &Line, look: Look) -> (LayoutJob, Vec<Range<usize>>) {
    let Look {
        size,
        line_height,
        bold,
    } = look;
    let mut job = LayoutJob::default();
    let mut places = Vec::new();
    let mut after_code = false;
    for span in line {
        let look = &span.look;
        let linked = look.link.as_deref().is_some_and(is_address);
        let is_file = look.link.is_some() && !linked;
        let mut format = TextFormat {
            font_id: if bold || look.bold {
                theme::medium(size)
            } else {
                theme::sans(size)
            },
            color: if linked || (is_file && !look.code) {
                color::accent_text()
            } else {
                color::text()
            },
            italics: look.italic,
            line_height: Some(size * line_height),
            ..Default::default()
        };
        if linked || is_file {
            format.underline = Stroke::new(1.0, color::accent_text().gamma_multiply(0.5));
        }
        if look.struck {
            format.strikethrough = Stroke::new(1.0, color::muted());
        }
        let start = job.text.chars().count();
        if look.code {
            format.font_id = theme::mono(size - 2.0);
            format.background = color::surface();
            format.valign = Align::Center;
            if !linked {
                format.color = color::inline_code();
            }
            format.background_margin = Margin::symmetric(AROUND_CODE, 0);
            format.background_corner_radius = CornerRadius::same(4);
        }
        let space = if look.code || after_code { AROUND } else { 0.0 };
        after_code = look.code;
        job.append(&span.text, space, format);
        places.push(start..job.text.chars().count());
    }
    (job, places)
}

fn written(ui: &mut Ui, cx: &mut ViewContext<'_>, line: &Line, look: Look) {
    let (job, places) = job(line, look);
    if line.iter().all(|span| span.look.link.is_none()) {
        ui.add(Label::new(WidgetText::from(job)).selectable(true));
        return;
    }
    let label = Label::new(WidgetText::from(job)).selectable(true);
    let (at, galley, mut resp) = label.layout_in_ui(ui);
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
    let pointed = resp.hover_pos().and_then(|pointer| {
        let index = galley.cursor_from_pos(pointer - at).index.0;
        let inside = galley.rect.translate(at.to_vec2()).contains(pointer);
        let place = places.iter().position(|place| place.contains(&index))?;
        line[place].look.link.clone().filter(|_| inside)
    });
    if let Some(address) = pointed {
        if resp.clicked() {
            cx.act(Action::OpenLink(address.clone()));
        }
        resp = resp
            .on_hover_text_at_pointer(&address)
            .on_hover_cursor(CursorIcon::PointingHand);
    }
    LabelSelectionState::label_text_selection(ui, &resp, at, galley, color::text(), Stroke::NONE);
}

fn indented(ui: &mut Ui, indent: f32, inside: impl FnOnce(&mut Ui)) -> Rect {
    let mut area = ui.available_rect_before_wrap();
    let left = area.left();
    area.min.x += indent;
    let place = UiBuilder::new()
        .max_rect(area)
        .layout(Layout::top_down(Align::Min));
    let rect = ui.scope_builder(place, inside).response.rect;
    rect.with_min_x(left)
}

fn quote(ui: &mut Ui, cx: &mut ViewContext<'_>, inside: &[Piece]) {
    let rect = indented(ui, 16.0, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        pieces(ui, cx, inside);
    });
    let bar = Rect::from_min_size(rect.min, vec2(3.0, rect.height()));
    ui.painter().rect_filled(bar, 2, color::input_border());
}

fn bullets(ui: &mut Ui, cx: &mut ViewContext<'_>, first: Option<u64>, items: &[Item]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (i, item) in items.iter().enumerate() {
            let number = first.map(|first| first.saturating_add(i as u64));
            let rect = ui
                .push_id(i, |ui| {
                    indented(ui, INDENT, |ui| {
                        ui.set_min_height(SIZE * LINE);
                        pieces(ui, cx, &item.pieces);
                    })
                })
                .inner;
            marker(ui, rect, number, item.done);
        }
    });
}

fn marker(ui: &Ui, item: Rect, number: Option<u64>, done: Option<bool>) {
    let p = ui.painter();
    let y = item.top() + SIZE * LINE / 2.0;
    if let Some(done) = done {
        let mark = Rect::from_center_size(pos2(item.left() + 9.0, y), Vec2::splat(15.0));
        let edge = Stroke::new(1.3, color::input_border());
        if done {
            p.rect_filled(mark, 4, color::accent());
            icons::paint(p, mark.shrink(2.5), Icon::Check, color::on_accent());
        } else {
            p.rect_stroke(mark, 4, edge, StrokeKind::Inside);
        }
        return;
    }
    match number {
        Some(number) => {
            let right = pos2(item.left() + INDENT - 7.0, y);
            let anchor = egui::Align2::RIGHT_CENTER;
            let text = format!("{number}.");
            p.text(right, anchor, text, theme::sans(SIZE), color::muted());
        }
        None => {
            let dot = pos2(item.left() + 11.0, y);
            p.circle_filled(dot, 2.4, color::muted());
        }
    }
}

fn table(ui: &mut Ui, cx: &mut ViewContext<'_>, table: &Table) {
    let columns = table.columns.len();
    if columns == 0 {
        return;
    }
    let mut wanted = vec![0.0_f32; columns];
    for (r, row) in table.rows.iter().enumerate() {
        for (cell, wanted) in row.iter().zip(&mut wanted) {
            let (job, _) = job(cell, Look::cell(r == 0));
            let width = ui.painter().layout_job(job).size().x + 1.0;
            *wanted = wanted.max(width.ceil() + CELL.x * 2.0);
        }
    }
    let widths = shared(&wanted, ui.available_width());
    ScrollArea::horizontal()
        .auto_shrink([true, true])
        .show(ui, |ui| rows(ui, cx, table, &widths));
}

fn rows(ui: &mut Ui, cx: &mut ViewContext<'_>, table: &Table, widths: &[f32]) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let total: f32 = widths.iter().sum();
    let start = ui.cursor().min;
    let back = ui.painter().add(egui::Shape::Noop);
    let mut lines = Vec::new();
    let mut header = start.y;
    for (r, row) in table.rows.iter().enumerate() {
        let top = ui.cursor().top();
        let mut bottom = top;
        let mut left = start.x;
        for (c, width) in widths.iter().enumerate() {
            let place = Rect::from_min_size(pos2(left, top), vec2(*width, f32::INFINITY));
            left += width;
            let Some(cell) = row.get(c) else {
                continue;
            };
            let align = match table.columns[c] {
                Alignment::Right => Align::Max,
                Alignment::Center => Align::Center,
                Alignment::Left => Align::Min,
            };
            let builder = UiBuilder::new()
                .id_salt((r, c))
                .max_rect(place.shrink2(vec2(CELL.x, 0.0)))
                .layout(Layout::top_down(align));
            let mut inside = ui.new_child(builder);
            inside.add_space(CELL.y);
            written(&mut inside, cx, cell, Look::cell(r == 0));
            bottom = bottom.max(inside.min_rect().bottom() + CELL.y);
        }
        ui.allocate_rect(
            Rect::from_min_max(pos2(start.x, top), pos2(start.x + total, bottom)),
            Sense::hover(),
        );
        if r == 0 {
            header = bottom;
        } else {
            lines.push(top);
        }
    }
    let whole = Rect::from_min_max(start, pos2(start.x + total, ui.cursor().top()));
    let edge = Stroke::new(1.0, color::border());
    let p = ui.painter();
    p.set(
        back,
        egui::Shape::Vec(vec![
            egui::Shape::rect_filled(whole, 10, color::bg()),
            egui::Shape::rect_filled(
                whole.with_max_y(header),
                egui::CornerRadius {
                    nw: 10,
                    ne: 10,
                    sw: 0,
                    se: 0,
                },
                color::tasks_bg(),
            ),
        ]),
    );
    for y in lines {
        p.hline(whole.x_range(), y, edge);
    }
    p.rect_stroke(whole, 10, edge, StrokeKind::Inside);
}

fn shared(wanted: &[f32], room: f32) -> Vec<f32> {
    let mut widths = wanted.to_vec();
    let mut squeezed: Vec<usize> = (0..wanted.len()).collect();
    let mut left = room;
    loop {
        let share = left / squeezed.len().max(1) as f32;
        let before = squeezed.len();
        squeezed.retain(|&i| {
            let fits = wanted[i] <= share;
            if fits {
                left -= wanted[i];
            }
            !fits
        });
        if squeezed.is_empty() {
            return widths;
        }
        if squeezed.len() == before {
            for i in squeezed {
                widths[i] = share.max(NARROWEST).floor();
            }
            return widths;
        }
    }
}

pub fn code_block(ui: &mut Ui, cx: &mut ViewContext<'_>, lang: &str, code: &str) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new()
                .inner_margin(Margin {
                    left: 14,
                    right: 6,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = if lang.is_empty() { "text" } else { lang };
                        ui.label(
                            egui::RichText::new(label)
                                .font(theme::mono(12.0))
                                .color(color::muted()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(IconButton::new(Icon::Copy, "Copy code").size(30.0, 15.0))
                                .clicked()
                            {
                                cx.act(Action::Copy(code.to_owned()));
                            }
                        });
                    });
                });
            widgets::divider(ui, 0.0);
            Frame::new()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ScrollArea::horizontal()
                        .id_salt("code")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let job = syntax::highlight(code, lang, 13.0, 1.65);
                            ui.add(Label::new(WidgetText::from(job)).selectable(true).extend());
                        });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_room() {
        assert_eq!(shared(&[50.0, 80.0], 400.0), [50.0, 80.0]);
        assert_eq!(shared(&[50.0, 900.0, 600.0], 450.0), [50.0, 200.0, 200.0]);
        assert_eq!(shared(&[300.0, 300.0], 100.0), [NARROWEST, NARROWEST]);
    }
}
