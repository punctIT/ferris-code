use eframe::egui::Color32;
use eframe::egui::text::{LayoutJob, TextFormat};

use common::client::code::Rgb;

use crate::ui::text::syntax::Span;
use crate::ui::text::syntax::coloring::lines;
use crate::ui::theme::{self, color};

pub fn highlight(code: &str, lang: &str, size: f32, line_height: f32) -> LayoutJob {
    let spans = lines(lang, code.lines());
    let mut job = one_line_wide();
    for (i, line) in code.lines().enumerate() {
        if i > 0 {
            let plain = format(color::code_text(), false, size, line_height);
            job.append("\n", 0.0, plain);
        }
        let spans = spans.get(i).map_or(&[][..], |spans| &spans[..]);
        append(&mut job, line, spans, size, line_height, 1.0);
    }
    job
}

pub fn line_job(text: &str, spans: &[Span], size: f32, fade: f32) -> LayoutJob {
    let mut job = one_line_wide();
    append(&mut job, text, spans, size, 1.0, fade);
    job
}

fn one_line_wide() -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job
}

fn append(job: &mut LayoutJob, text: &str, spans: &[Span], size: f32, lh: f32, fade: f32) {
    let mut at = 0;
    for span in spans {
        let (start, end) = (
            (span.start as usize).min(text.len()),
            (span.end as usize).min(text.len()),
        );
        if start > at {
            job.append(
                &text[at..start],
                0.0,
                format(faded(color::code_text(), fade), false, size, lh),
            );
        }
        if end > start && text.is_char_boundary(start) && text.is_char_boundary(end) {
            job.append(
                &text[start..end],
                0.0,
                format(faded(shown(span.color), fade), span.italic, size, lh),
            );
        }
        at = at.max(end);
    }
    if at < text.len() {
        job.append(
            &text[at..],
            0.0,
            format(faded(color::code_text(), fade), false, size, lh),
        );
    }
}

fn faded(c: Color32, fade: f32) -> Color32 {
    if fade >= 1.0 {
        c
    } else {
        c.gamma_multiply(fade)
    }
}

fn shown([r, g, b]: Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn format(color: Color32, italics: bool, size: f32, line_height: f32) -> TextFormat {
    TextFormat {
        font_id: theme::mono(size),
        color,
        italics,
        line_height: Some(size * line_height),
        ..Default::default()
    }
}
