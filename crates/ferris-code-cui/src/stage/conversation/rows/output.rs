use appcui::graphics::{CharAttribute, Color};

use crate::look::{colors, ink};
use crate::text::width::{clean, cut};
use crate::text::wrapping::wrap_exactly;
use crate::text::{Row, Run};

const LAST_LINES: usize = 6;
const MOST_LINES: usize = 600;

const GOOD: &[&str] = &["Finished", "Successfully", "BUILD SUCCESS", "PASS", "ok "];
const BAD: &[&str] = &[
    "error",
    "Error",
    "ERROR",
    "npm ERR!",
    "fatal:",
    "Traceback",
    "BUILD FAIL",
    "FAIL",
];
const CAREFUL: &[&str] = &["warning", "Warning", "WARN"];
const GOOD_SIGNS: [char; 2] = ['✓', '✔'];
const BAD_SIGNS: [char; 3] = ['✗', '✕', '✖'];

pub fn printed(lines: &[String], is_whole: bool, width: usize) -> Vec<Row> {
    let p = colors();
    let most = if is_whole { MOST_LINES } else { LAST_LINES };
    let hidden = lines.len().saturating_sub(most);
    let mut rows = Vec::new();
    if hidden > 0 {
        let more = format!("… {hidden} lines before");
        rows.push(Row::of(more, ink(p.muted)).on(p.code_bg, 0));
    }
    for line in &lines[hidden..] {
        let line = clean(line);
        let look = ink(tint(&line));
        if is_whole {
            rows.extend(wrapped(&line, look, width));
        } else {
            rows.push(Row::of(cut(&line, width), look).on(p.code_bg, 0));
        }
    }
    rows
}

pub fn given(lines: &[String], width: usize) -> Vec<Row> {
    let p = colors();
    let shown = lines.iter().take(MOST_LINES);
    let mut rows = Vec::new();
    for line in shown {
        rows.extend(wrapped(&clean(line), ink(p.code_text), width));
    }
    let hidden = lines.len().saturating_sub(MOST_LINES);
    if hidden > 0 {
        let more = format!("… {hidden} more lines");
        rows.push(Row::of(more, ink(p.muted)).on(p.code_bg, 0));
    }
    rows
}

fn wrapped(line: &str, look: CharAttribute, width: usize) -> impl Iterator<Item = Row> + use<> {
    let parts = wrap_exactly(&[Run::new(line, look)], width);
    let last = parts.len() - 1;
    let rows = parts.into_iter().enumerate();
    rows.map(move |(i, part)| {
        let mut row = Row::new(part).on(colors().code_bg, 0);
        row.goes_on = (i < last).then_some("");
        row
    })
}

fn tint(line: &str) -> Color {
    let p = colors();
    let line = line.trim_start();
    let starts = |words: &[&str]| words.iter().any(|word| line.starts_with(word));
    if starts(BAD) || line.starts_with(BAD_SIGNS) {
        p.red
    } else if starts(CAREFUL) {
        p.yellow
    } else if starts(GOOD) || line.starts_with(GOOD_SIGNS) {
        p.green
    } else {
        p.code_text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_output_shows_how_it_ends() {
        let lines: Vec<String> = (1..=40).map(|n| format!("line {n}")).collect();
        let text = |is_whole| -> Vec<String> {
            let rows = printed(&lines, is_whole, 20);
            rows.iter().map(Row::text).collect()
        };
        let short = text(false);
        assert_eq!(short.len(), LAST_LINES + 1);
        assert_eq!(short[0], "… 34 lines before");
        assert_eq!(short.last().unwrap(), "line 40");
        assert_eq!(text(true).len(), 40);
    }

    #[test]
    fn what_went_wrong_stands_out() {
        assert_eq!(tint("  error: no such file"), colors().red);
        assert_eq!(tint("✓ 3 tests"), colors().green);
        assert_eq!(tint("warning: unused"), colors().yellow);
        assert_eq!(tint("reading errors"), colors().code_text);
    }
}
