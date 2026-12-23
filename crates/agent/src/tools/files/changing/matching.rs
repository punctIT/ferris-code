use std::ops::Range;

use crate::tools::action::report::{clip, numbered};

const MOST_SHOWN: usize = 30;
const LONGEST_LINE: usize = 200;
const LONG_WORD: usize = 3;

#[derive(Debug, PartialEq, Eq)]
pub struct Match {
    pub at: Range<usize>,
    pub new: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shift<'a> {
    Same,
    Deeper(&'a str),
    Shallower(&'a str),
}

pub fn find(text: &str, old: &str, new: &str) -> Vec<Match> {
    let found = find_lines(text, old, new);
    if !found.is_empty() {
        return found;
    }
    let Some(old) = without_numbers(old) else {
        return Vec::new();
    };
    let unnumbered = without_numbers(new);
    find_lines(text, &old, unnumbered.as_deref().unwrap_or(new))
}

fn find_lines(text: &str, old: &str, new: &str) -> Vec<Match> {
    let body = old.strip_suffix('\n').unwrap_or(old);
    let wanted: Vec<&str> = body.split('\n').collect();
    if wanted.iter().all(|line| line.trim().is_empty()) {
        return Vec::new();
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let mut found = Vec::new();
    let (mut next, mut start) = (0, 0);
    while let Some(here) = lines.get(next..next + wanted.len()) {
        let fresh = shift_of(here, &wanted).and_then(|shift| moved(new, shift));
        let passed = fresh.as_ref().map_or(1, |_| here.len());
        let size: usize = here[..passed].iter().map(|line| line.len() + 1).sum();
        if let Some(fresh) = fresh {
            let end = start + size - 1;
            let is_followed = body.len() < old.len() && text[end..].starts_with('\n');
            found.push(Match {
                at: start..end + usize::from(is_followed),
                new: written_as(&fresh, here, &wanted),
            });
        }
        next += passed;
        start += size;
    }
    found
}

fn shift_of<'a>(here: &[&'a str], wanted: &[&'a str]) -> Option<Shift<'a>> {
    let mut all = None;
    for (here, wanted) in here.iter().zip(wanted) {
        if !same(here.trim(), wanted.trim()) {
            return None;
        }
        if here.trim().is_empty() {
            continue;
        }
        let (here, wanted) = (indent(here), indent(wanted));
        let shift = if here == wanted {
            Shift::Same
        } else if let Some(more) = here.strip_suffix(wanted) {
            Shift::Deeper(more)
        } else {
            Shift::Shallower(wanted.strip_suffix(here)?)
        };
        if *all.get_or_insert(shift) != shift {
            return None;
        }
    }
    all
}

fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

fn moved(new: &str, shift: Shift<'_>) -> Option<String> {
    let lines = new.split('\n').map(|line| match shift {
        _ if line.trim().is_empty() => Some(line.to_owned()),
        Shift::Same => Some(line.to_owned()),
        Shift::Deeper(more) => Some(format!("{more}{line}")),
        Shift::Shallower(less) => line.strip_prefix(less).map(str::to_owned),
    });
    let lines: Option<Vec<String>> = lines.collect();
    lines.map(|lines| lines.join("\n"))
}

fn simple(letter: char) -> char {
    match letter {
        '\u{2018}' | '\u{2019}' => '\'',
        '\u{201c}' | '\u{201d}' => '"',
        '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
        '\u{a0}' | '\u{2009}' | '\u{202f}' => ' ',
        letter => letter,
    }
}

fn same(one: &str, other: &str) -> bool {
    one.chars().map(simple).eq(other.chars().map(simple))
}

fn written_as(new: &str, here: &[&str], wanted: &[&str]) -> String {
    let pairs = here.iter().zip(wanted);
    let letters = pairs.flat_map(|(here, wanted)| wanted.trim().chars().zip(here.trim().chars()));
    let mut others: Vec<(char, char)> = letters.filter(|(wrote, is)| wrote != is).collect();
    others.sort_unstable();
    others.dedup();
    let right = |letter: char| {
        let other = others.iter().find(|(wrote, _)| *wrote == letter);
        other.map_or(letter, |(_, is)| *is)
    };
    new.chars().map(right).collect()
}

fn without_numbers(text: &str) -> Option<String> {
    let mut any = false;
    let lines = text.split('\n').map(|line| {
        if line.trim().is_empty() {
            return Some(line);
        }
        any = true;
        let rest = line.trim_start();
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let after = &rest[digits..];
        let after = after
            .strip_prefix('\t')
            .or_else(|| after.strip_prefix(": "));
        after.filter(|_| digits > 0)
    });
    let lines: Option<Vec<&str>> = lines.collect();
    lines.filter(|_| any).map(|lines| lines.join("\n"))
}

pub fn closest(text: &str, old: &str) -> Option<String> {
    let unnumbered = without_numbers(old);
    let old = unnumbered.as_deref().unwrap_or(old);
    let wanted: Vec<&str> = old.trim_end().lines().take(MOST_SHOWN).collect();
    let lines: Vec<&str> = text.lines().collect();
    let start = most_alike(&lines, &wanted).or_else(|| sharing_words(&lines, &wanted))?;
    let end = (start + wanted.len() + 1).min(lines.len());
    let start = start.saturating_sub(1);
    let shown = lines[start..end].iter().enumerate();
    let shown = shown.map(|(i, line)| numbered(start + i + 1, &clip(line, LONGEST_LINE)));
    Some(shown.collect::<Vec<_>>().join("\n"))
}

fn says_something(line: &str) -> bool {
    line.chars().filter(|c| c.is_alphanumeric()).count() >= LONG_WORD
}

fn most_alike(lines: &[&str], wanted: &[&str]) -> Option<usize> {
    let alike = |start: usize| {
        let pairs = lines[start..].iter().zip(wanted);
        let alike = pairs
            .filter(|(line, wanted)| says_something(wanted) && same(line.trim(), wanted.trim()));
        alike.count()
    };
    let scores = (0..lines.len()).map(|start| (alike(start), start));
    let best = scores.max_by_key(|(score, start)| (*score, lines.len() - start));
    best.filter(|(score, _)| *score > 0).map(|(_, start)| start)
}

fn sharing_words(lines: &[&str], wanted: &[&str]) -> Option<usize> {
    let words = |line: &str| -> Vec<String> {
        let words = line.split(|c: char| !c.is_alphanumeric() && c != '_');
        let words = words.filter(|word| word.len() >= LONG_WORD);
        words.map(str::to_lowercase).collect()
    };
    let longest = wanted.iter().enumerate().max_by_key(|(_, line)| line.len());
    let (place, line) = longest?;
    let mine = words(line);
    let shared = |line: &str| {
        let theirs = words(line);
        mine.iter().filter(|word| theirs.contains(word)).count()
    };
    let scores = lines.iter().enumerate().map(|(i, line)| (shared(line), i));
    let (score, best) = scores.max_by_key(|(score, i)| (*score, lines.len() - i))?;
    let is_close = score >= 2 && score * 2 >= mine.len();
    is_close.then(|| best.saturating_sub(place))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "\
class Shop:
    def open(self):
        self.lights = \"on\"

        self.doors = 2
    def close(self):
        self.lights = \"off\"
";

    fn changed(old: &str, new: &str) -> Option<String> {
        let found = find(TEXT, old, new);
        let [only] = &found[..] else {
            return None;
        };
        let mut text = TEXT.to_owned();
        text.replace_range(only.at.clone(), &only.new);
        Some(text)
    }

    #[test]
    fn spaces_at_the_end_of_lines_dont_matter() {
        let expected = TEXT.replace("doors = 2", "doors = 3");
        let old = "        self.lights = \"on\"  \n  \n        self.doors = 2 \n";
        let new = "        self.lights = \"on\"\n\n        self.doors = 3\n";
        assert_eq!(changed(old, new), Some(expected));
    }

    #[test]
    fn text_moved_to_the_side_is_moved_back() {
        let expected = TEXT.replace(
            "    def close(self):\n        self.lights = \"off\"",
            "    def close(self):\n        self.lights = \"dim\"\n\n        self.doors = 0",
        );
        let old = "def close(self):\n    self.lights = \"off\"";
        let new = "def close(self):\n    self.lights = \"dim\"\n\n    self.doors = 0";
        assert_eq!(changed(old, new), Some(expected.clone()));
        let deeper = |text: &str| {
            let lines = text.lines().map(|line| match line {
                "" => String::new(),
                line => format!("        {line}"),
            });
            lines.collect::<Vec<_>>().join("\n")
        };
        assert_eq!(changed(&deeper(old), &deeper(new)), Some(expected));
        assert_eq!(changed(&deeper(old), new), None);
        assert_eq!(changed("def open(self):\nself.lights = \"on\"", "x"), None);
    }

    #[test]
    fn copied_line_numbers_are_left_out() {
        let expected = TEXT.replace("doors = 2", "doors = 4");
        let new = "        self.doors = 4";
        for old in ["5\t        self.doors = 2", "  5: self.doors = 2"] {
            let new = if old.contains('\t') { new } else { new.trim() };
            assert_eq!(changed(old, new), Some(expected.clone()));
        }
        let new = "5\t        self.doors = 4\n";
        assert_eq!(changed("5\t        self.doors = 2\n", new), Some(expected));
    }

    #[test]
    fn typographic_letters_become_the_ones_in_the_file() {
        let expected = TEXT.replace("\"off\"", "\"dim\"");
        let old = "self.lights = \u{201c}off\u{201d}";
        let new = "self.lights = \u{201c}dim\u{201d}";
        assert_eq!(changed(old, new), Some(expected));
    }

    #[test]
    fn a_line_can_be_taken_out_whole() {
        let expected = TEXT.replace("        self.doors = 2\n", "");
        assert_eq!(changed("self.doors = 2\n", ""), Some(expected));
        assert_eq!(find(TEXT, "\n \n", "x"), []);
        assert_eq!(find("a = 1\nb\n  a = 1 \n", "a = 1", "a = 2").len(), 2);
    }

    #[test]
    fn the_closest_place_is_shown() {
        let old = "    def open(self):\n        self.lights = \"bright\"\n";
        let shown = closest(TEXT, old).unwrap();
        assert!(shown.starts_with("1\tclass Shop:\n2\t    def open(self):\n3\t"));
        assert_eq!(shown.lines().count(), 4);
        let shown = closest(TEXT, "self.lights.set(\"off\")").unwrap();
        assert!(shown.contains("7\t        self.lights = \"off\""));
        assert_eq!(closest(TEXT, "import nothing"), None);
        assert_eq!(closest("", "a"), None);
    }
}
