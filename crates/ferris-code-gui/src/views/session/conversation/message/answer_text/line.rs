use std::ops::Range;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Align, CornerRadius, CursorIcon, Label, Margin, Stroke, Ui, WidgetText};

use crate::state::Action;
use crate::ui::text::markdown::{Line, is_address};
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;

pub(super) const SIZE: f32 = 15.0;
pub(super) const LINE: f32 = 1.65;

#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) size: f32,
    pub(super) line_height: f32,
    pub(super) bold: bool,
}

impl Look {
    pub(super) const BODY: Self = Self {
        size: SIZE,
        line_height: LINE,
        bold: false,
    };

    pub(super) fn cell(is_header: bool) -> Self {
        Self {
            size: 14.0,
            line_height: 1.5,
            bold: is_header,
        }
    }
}

pub(super) const AROUND_CODE: i8 = 2;
pub(super) const AROUND: f32 = 2.0;

pub(super) fn job(line: &Line, look: Look) -> (LayoutJob, Vec<Range<usize>>) {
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

pub(super) fn written(ui: &mut Ui, cx: &mut ViewContext<'_>, line: &Line, look: Look) {
    let (job, places) = job(line, look);
    if line.iter().all(|span| span.look.link.is_none()) {
        selection::label(ui, Label::new(WidgetText::from(job)));
        return;
    }
    let label = Label::new(WidgetText::from(job));
    let (at, galley, mut resp) = selection::place(ui, label);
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
    selection::show(ui, &resp, at, galley, color::text());
}
