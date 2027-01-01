use common::client::code::{self, Span};

use crate::desk::Action;
use crate::look::{code_colors, color, colors, ink, italic};
use crate::text::width::clean;
use crate::text::wrapping::wrap_exactly;
use crate::text::{Row, Run};

pub fn code_rows(lang: &str, code: &str, width: usize) -> (Vec<Row>, bool) {
    let p = colors();
    let inside = width.saturating_sub(3);
    let mut head = Row::new(vec![Run::new("  ", ink(p.muted))]).on(p.code_bg, 0);
    let name = if lang.is_empty() { "text" } else { lang };
    let copy = Run::new("copy ", ink(p.muted)).doing(Action::Copy(code.to_owned()));
    head.runs.push(Run::new(name, ink(p.muted)));
    head.put_at_end(vec![copy], width);
    let mut rows = vec![head];
    let (lines, is_waiting) = code_lines(lang, code.lines());
    for line in lines {
        let parts = wrap_exactly(&line, inside);
        let last = parts.len() - 1;
        for (i, part) in parts.into_iter().enumerate() {
            let mut row = Row::new(part).on(p.code_bg, 0);
            row.put_before(&[Run::new("  ", ink(p.muted))]);
            row.goes_on = (i < last).then_some("");
            rows.push(row);
        }
    }
    rows.push(Row::default().on(p.code_bg, 0));
    (rows, is_waiting)
}

pub fn code_lines<'a, I>(lang: &str, lines: I) -> (Vec<Vec<Run>>, bool)
where
    I: IntoIterator<Item = &'a str> + Clone,
{
    let spans = code::lines(lang, lines.clone(), &code_colors());
    let mut count = 0;
    let colored = lines.into_iter().enumerate().map(|(i, line)| {
        count += 1;
        let spans = spans.get(i).map_or(&[][..], |spans| &spans[..]);
        runs(line, spans)
    });
    let colored: Vec<Vec<Run>> = colored.collect();
    (colored, count > 0 && spans.is_empty())
}

fn runs(line: &str, spans: &[Span]) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut at = 0;
    for span in spans {
        let end = (span.end as usize).min(line.len());
        let Some(text) = line.get(at..end).filter(|text| !text.is_empty()) else {
            continue;
        };
        let look = if span.italic {
            italic(color(span.color))
        } else {
            ink(color(span.color))
        };
        runs.push(Run::new(clean(text), look));
        at = end;
    }
    if let Some(rest) = line.get(at..).filter(|rest| !rest.is_empty()) {
        runs.push(Run::new(clean(rest), ink(colors().code_text)));
    }
    runs
}
