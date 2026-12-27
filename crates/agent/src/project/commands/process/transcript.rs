use std::collections::VecDeque;

use crate::project::commands::process::noise::without_noise;

const MOST_FIRST: usize = 32 * 1024;
const MOST_LAST: usize = 96 * 1024;
const LONGEST_LINE: usize = 2000;
const TAB: &str = "    ";

#[derive(Debug, Default)]
pub struct Transcript {
    first: Vec<u8>,
    last: VecDeque<u8>,
    lost: bool,
    written: usize,
}

impl Transcript {
    pub fn written(&self) -> usize {
        self.written
    }

    pub fn add(&mut self, bytes: &[u8]) {
        self.written += bytes.len();
        let room = MOST_FIRST.saturating_sub(self.first.len());
        let (first, rest) = bytes.split_at(room.min(bytes.len()));
        self.first.extend_from_slice(first);
        self.last.extend(rest);
        if self.last.len() > MOST_LAST {
            self.last.drain(..self.last.len() - MOST_LAST);
            self.lost = true;
        }
    }

    fn lines(&self) -> (Vec<String>, Vec<String>) {
        let mut all = self.first.clone();
        if !self.lost {
            all.extend(&self.last);
            return (tidy(&all), Vec::new());
        }
        let last: Vec<u8> = self.last.iter().copied().collect();
        (tidy(&all), tidy(&last))
    }

    pub fn last_lines(&self, most: usize) -> Vec<String> {
        let (first, last) = self.lines();
        let mut lines = if last.is_empty() { first } else { last };
        lines.drain(..lines.len().saturating_sub(most));
        lines
    }

    pub fn shortened(&self, most_bytes: usize) -> String {
        let (start, end) = self.lines();
        without_the_middle(without_noise(start), without_noise(end), most_bytes)
    }

    pub fn since(&self, heard: usize, most_bytes: usize) -> String {
        if heard == 0 {
            return self.shortened(most_bytes);
        }
        let news = without_noise(self.lines_since(heard));
        without_the_middle(news, Vec::new(), most_bytes)
    }

    pub fn lines_since(&self, heard: usize) -> Vec<String> {
        let mut all = self.first.clone();
        all.extend(&self.last);
        let least = if self.lost { self.first.len() } else { 0 };
        let known = all.len().saturating_sub(self.written.saturating_sub(heard));
        let known = known.max(least);
        let line = all[..known].iter().rposition(|byte| *byte == b'\n');
        tidy(&all[line.map_or(0, |end| end + 1).max(least)..])
    }
}

fn without_the_middle(mut start: Vec<String>, mut end: Vec<String>, most_bytes: usize) -> String {
    let size = |lines: &[String]| lines.iter().map(|line| line.len() + 1).sum::<usize>();
    if end.is_empty() {
        if size(&start) <= most_bytes {
            return start.join("\n");
        }
        end.clone_from(&start);
    }
    let mut room = most_bytes / 3;
    let fits = |line: &String, room: &mut usize| {
        let fits = line.len() < *room;
        *room = room.saturating_sub(line.len() + 1);
        fits
    };
    let kept = start.iter().take_while(|line| fits(line, &mut room));
    start.truncate(kept.count());
    let mut room = most_bytes - most_bytes / 3;
    let kept = end.iter().rev().take_while(|line| fits(line, &mut room));
    let kept = kept.count();
    end.drain(..end.len() - kept);
    start.push("[The middle was left out]".into());
    start.append(&mut end);
    start.join("\n")
}

fn tidy(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let text = without_escapes(&text);
    let lines = text.split('\n').map(|line| {
        let line = line.trim_end();
        let line = line.rsplit('\r').next().unwrap_or(line);
        let mut line = line.replace('\t', TAB);
        if let Some((end, _)) = line.char_indices().nth(LONGEST_LINE) {
            line.truncate(end);
            line.push('…');
        }
        line
    });
    let mut lines: Vec<String> = lines.collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

fn without_escapes(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                Some('[') => while chars.next().is_some_and(|c| !('@'..='~').contains(&c)) {},
                Some(']') => {
                    while let Some(c) = chars.next_if(|c| *c != '\n') {
                        if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\n' | '\r' | '\t' => clean.push(c),
            c if c.is_control() => {}
            c => clean.push(c),
        }
    }
    clean
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Transcript {
        let mut transcript = Transcript::default();
        for piece in text.as_bytes().chunks(1000) {
            transcript.add(piece);
        }
        transcript
    }

    #[test]
    fn only_what_a_person_would_see_is_kept() {
        let text = "\u{1b}[32mok\u{1b}[0m\t1\r\n10%\r55%\r100%\n\u{1b}]0;title\u{7}end\u{8}\n\n";
        assert_eq!(of(text).last_lines(9), ["ok    1", "100%", "end"]);
        assert_eq!(of(text).last_lines(1), ["end"]);
        assert_eq!(of(text).shortened(100), "ok    1\n100%\nend");
        assert_eq!(of("").shortened(100), "");
    }

    #[test]
    fn only_what_is_new_is_told_again() {
        let mut transcript = of("one\ntwo\n");
        let heard = transcript.written();
        assert_eq!(transcript.since(0, 100), "one\ntwo");
        assert_eq!(transcript.since(heard, 100), "");
        transcript.add(b"three\nfo");
        assert_eq!(transcript.since(heard, 100), "three\nfo");
        let heard = transcript.written();
        transcript.add(b"ur\n");
        assert_eq!(transcript.since(heard, 100), "four");
        let text: String = (1..=40_000).map(|n| format!("line {n}\n")).collect();
        transcript.add(text.as_bytes());
        let news = transcript.since(heard, 3000);
        assert!(!news.contains("three") && news.ends_with("\nline 40000"));
    }

    #[test]
    fn long_output_loses_its_middle() {
        let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
        let short = of(&text).shortened(300);
        assert!(short.len() < 340);
        assert!(short.starts_with("line 1\n") && short.ends_with("\nline 300"));
        assert_eq!(short.matches("[The middle was left out]").count(), 1);

        let text: String = (1..=40_000).map(|n| format!("line {n}\n")).collect();
        let long = of(&text);
        assert!(long.lost && long.last.len() == MOST_LAST);
        let short = long.shortened(3000);
        assert!(short.starts_with("line 1\n") && short.ends_with("\nline 40000"));
        assert_eq!(long.last_lines(2), ["line 39999", "line 40000"]);
    }
}
