use std::ops::Range;

use crate::text::Run;
use crate::text::width::columns;

pub struct Wrapped {
    pub runs: Vec<Run>,
    pub goes_on: bool,
}

pub fn wrap(runs: &[Run], width: usize) -> Vec<Wrapped> {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let lines = lines(&text, width);
    let last = lines.len() - 1;
    let trimmed = |(i, line): (usize, Range<usize>)| {
        let written = &text[line.clone()];
        Wrapped {
            runs: between(runs, line.start..line.start + written.trim_end().len()),
            goes_on: i < last && !written.ends_with('\n'),
        }
    };
    lines.into_iter().enumerate().map(trimmed).collect()
}

pub fn wrap_exactly(runs: &[Run], width: usize) -> Vec<Vec<Run>> {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let mut lines = Vec::new();
    let (mut start, mut wide) = (0, 0);
    for (at, c) in text.char_indices() {
        if wide + columns(c) > width.max(2) {
            lines.push(between(runs, start..at));
            (start, wide) = (at, 0);
        }
        wide += columns(c);
    }
    lines.push(between(runs, start..text.len()));
    lines
}

pub fn lines(text: &str, width: usize) -> Vec<Range<usize>> {
    let width = width.max(2);
    let mut lines = Vec::new();
    let (mut start, mut wide) = (0, 0);
    let mut space: Option<(usize, usize)> = None;
    for (at, c) in text.char_indices() {
        if c == '\n' {
            lines.push(start..at + 1);
            (start, wide, space) = (at + 1, 0, None);
            continue;
        }
        if c == ' ' {
            wide += 1;
            space = Some((at + 1, wide));
            continue;
        }
        if wide + columns(c) > width {
            let (cut, before) = space.unwrap_or((at, wide));
            lines.push(start..cut);
            (start, wide, space) = (cut, wide - before, None);
        }
        wide += columns(c);
    }
    lines.push(start..text.len());
    lines
}

fn between(runs: &[Run], place: Range<usize>) -> Vec<Run> {
    let mut found = Vec::new();
    let mut start = 0;
    for run in runs {
        let end = start + run.text.len();
        let (from, to) = (place.start.max(start), place.end.min(end));
        if from < to {
            found.push(Run {
                text: run.text[from - start..to - start].to_owned(),
                look: run.look,
                act: run.act.clone(),
            });
        }
        start = end;
    }
    found
}

#[cfg(test)]
mod tests {
    use appcui::graphics::CharAttribute;

    use super::*;

    fn wrapped(text: &str, width: usize) -> Vec<String> {
        let look = CharAttribute::default();
        let (first, second) = text.split_at(text.len() / 2);
        let runs = [Run::new(first, look), Run::new(second, look)];
        let text = |line: Wrapped| line.runs.into_iter().map(|run| run.text).collect();
        wrap(&runs, width).into_iter().map(text).collect()
    }

    #[test]
    fn words_stay_whole_when_they_fit() {
        assert_eq!(wrapped("one two three", 8), ["one two", "three"]);
        assert_eq!(wrapped("one two three", 7), ["one two", "three"]);
        assert_eq!(wrapped("abcdefgh ij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(wrapped("a\n\nb", 4), ["a", "", "b"]);
        assert_eq!(wrapped("", 4), [""]);
    }

    #[test]
    fn every_letter_of_a_text_is_in_one_line() {
        for text in [
            "one  two   three\nfour",
            "日本語 crab 日本語",
            "\n",
            "end\n",
        ] {
            for width in 1..12 {
                let lines = lines(text, width);
                let whole: String = lines.iter().map(|line| &text[line.clone()]).collect();
                assert_eq!(whole, text);
            }
        }
    }
}
