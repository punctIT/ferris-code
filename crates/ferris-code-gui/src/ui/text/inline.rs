use eframe::egui::{
    FontId,
    text::{LayoutJob, TextFormat},
};

use crate::ui::theme::{self, color};

const SIZE: f32 = 15.0;
const LINE: f32 = 1.55;

pub fn layout(text: &str, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let line_height = Some(SIZE * LINE);

    let plain = TextFormat {
        font_id: theme::sans(SIZE),
        color: color::text(),
        line_height,
        ..Default::default()
    };
    let bold = TextFormat {
        font_id: theme::medium(SIZE),
        ..plain.clone()
    };
    let code = TextFormat {
        font_id: FontId::monospace(SIZE - 2.0),
        color: color::inline_code(),
        background: color::surface(),
        line_height,
        valign: eframe::egui::Align::Center,
        ..Default::default()
    };

    for (i, part) in text.split('`').enumerate() {
        if part.is_empty() {
            continue;
        }
        if i % 2 == 1 {
            job.append(&format!("\u{2009}{part}\u{2009}"), 0.0, code.clone());
            continue;
        }
        for (j, piece) in part.split("**").enumerate() {
            if !piece.is_empty() {
                let fmt = if j % 2 == 1 { &bold } else { &plain };
                job.append(piece, 0.0, fmt.clone());
            }
        }
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_code_and_bold() {
        let job = layout("use `Vec` and **not** arrays", 400.0);
        let texts: Vec<&str> = job
            .sections
            .iter()
            .map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0])
            .collect();
        assert_eq!(
            texts,
            ["use ", "\u{2009}Vec\u{2009}", " and ", "not", " arrays"]
        );
    }
}
