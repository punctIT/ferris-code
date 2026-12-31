use common::{Diff, DiffLineKind};

use crate::look::{colors, ink};
use crate::text::markdown::code_lines;
use crate::text::wrapping::wrap_exactly;
use crate::text::{Row, Run};

pub fn diff_rows(diff: &Diff, lang: &str, width: usize) -> (Vec<Row>, bool) {
    let p = colors();
    let texts = diff.lines.iter().map(|line| line.text.as_str());
    let (texts, is_waiting) = code_lines(lang, texts);
    let last = diff.lines.iter().map(|line| line.number).max();
    let digits = last.unwrap_or(1).to_string().len().max(3);
    let inside = width.saturating_sub(digits + 4);
    let mut rows = Vec::new();
    for (line, text) in diff.lines.iter().zip(texts) {
        let (sign, tint, back, gutter) = match line.kind {
            DiffLineKind::Context => (" ", p.muted, p.code_bg, p.disabled),
            DiffLineKind::Added => ("+", p.green, p.diff_add_bg, p.diff_add_gutter),
            DiffLineKind::Removed => ("-", p.red, p.diff_del_bg, p.diff_del_gutter),
            DiffLineKind::Gap => {
                let gap = format!("{:>digits$} ⋯", "");
                rows.push(Row::of(gap, ink(p.disabled)).on(p.code_bg, 0));
                continue;
            }
        };
        let parts = wrap_exactly(&text, inside);
        let end = parts.len() - 1;
        for (i, part) in parts.into_iter().enumerate() {
            let (number, sign) = match i {
                0 => (line.number.to_string(), sign),
                _ => (String::new(), " "),
            };
            let mut row = Row::new(part).on(back, 0);
            row.put_before(&[
                Run::new(format!("{number:>digits$} "), ink(gutter)),
                Run::new(format!("{sign} "), ink(tint)),
            ]);
            row.goes_on = (i < end).then_some("");
            rows.push(row);
        }
    }
    (rows, is_waiting)
}

#[cfg(test)]
mod tests {
    use common::DiffLine;

    use super::*;

    #[test]
    fn a_change_shows_its_lines_and_their_numbers() {
        let line = |kind, number, text: &str| DiffLine {
            kind,
            number,
            text: text.into(),
        };
        let diff = Diff {
            lines: vec![
                line(DiffLineKind::Context, 7, "let a = 1;"),
                line(DiffLineKind::Removed, 8, "old"),
                line(DiffLineKind::Added, 8, "a longer new line"),
                line(DiffLineKind::Gap, 0, ""),
            ],
            added: 1,
            removed: 1,
        };
        let (rows, _) = diff_rows(&diff, "rs", 19);
        let text: Vec<String> = rows.iter().map(Row::text).collect();
        assert_eq!(
            text,
            [
                "  7   let a = 1;",
                "  8 - old",
                "  8 + a longer new",
                "       line",
                "    ⋯",
            ]
        );
        assert_eq!(rows[2].back, Some(colors().diff_add_bg));
        assert_eq!(rows[2].goes_on, Some(""));
    }
}
