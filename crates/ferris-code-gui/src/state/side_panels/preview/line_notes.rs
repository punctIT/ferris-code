use std::ops::RangeInclusive;

const MOST_CODE: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineNote {
    from: usize,
    to: usize,
    code: String,
    pub text: String,
    pub is_new: bool,
}

#[derive(Debug, Default)]
pub struct LineNotes {
    pub open: Option<LineNote>,
    sent: Vec<(u64, usize)>,
}

fn without_edges(line: Option<&&str>) -> String {
    line.map_or("", |line| line.trim()).to_owned()
}

impl LineNote {
    pub fn lines(&self) -> RangeInclusive<usize> {
        self.from.min(self.to)..=self.from.max(self.to)
    }

    fn message(&self, path: &str) -> Option<String> {
        let wish = self.text.trim();
        if wish.is_empty() {
            return None;
        }
        let lines = self.lines();
        let (first, last) = (lines.start() + 1, lines.end() + 1);
        let place = match first == last {
            true => format!("`{path}`, line {first}"),
            false => format!("`{path}`, lines {first} to {last}"),
        };
        if self.code.is_empty() || self.code.contains('`') {
            return Some(format!("{place}:\n\n{wish}"));
        }
        let code: String = self.code.chars().take(MOST_CODE).collect();
        let which = if first == last { "" } else { "from " };
        Some(format!("{place}, {which}`{code}`:\n\n{wish}"))
    }
}

impl LineNotes {
    pub fn start(&mut self, line: usize, lines: &[&str]) {
        let text = self.open.take().map(|before| before.text);
        self.open = Some(LineNote {
            from: line,
            to: line,
            code: without_edges(lines.get(line)),
            text: text.unwrap_or_default(),
            is_new: true,
        });
    }

    pub fn reach(&mut self, line: usize, lines: &[&str]) {
        if let Some(note) = &mut self.open {
            note.to = line.min(lines.len().saturating_sub(1));
            note.code = without_edges(lines.get(*note.lines().start()));
        }
    }

    pub fn follow(&mut self, lines: &[&str]) {
        let Some(note) = &mut self.open else {
            return;
        };
        let first = *note.lines().start();
        let is_it = |line: usize| lines.get(line).is_some_and(|line| line.trim() == note.code);
        if is_it(first) {
            return;
        }
        let height = note.lines().count() - 1;
        let near = (0..lines.len()).filter(|line| !note.code.is_empty() && is_it(*line));
        let last = lines.len().saturating_sub(1);
        let now = near.min_by_key(|line| line.abs_diff(first));
        let now = now.unwrap_or(first).min(last);
        (note.from, note.to) = (now, (now + height).min(last));
        note.code = without_edges(lines.get(now));
    }

    pub fn send(&mut self, path: &str, version: u64) -> Option<String> {
        let note = self.open.as_ref()?;
        let message = note.message(path)?;
        self.sent.retain(|(known, _)| *known == version);
        self.sent.extend(note.lines().map(|line| (version, line)));
        self.open = None;
        Some(message)
    }

    pub fn was_sent(&self, version: u64, line: usize) -> bool {
        self.sent.contains(&(version, line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: [&str; 4] = ["fn main() {", "    let width = 5;", "    draw(width);", "}"];

    fn noted(line: usize, text: &str) -> LineNotes {
        let mut notes = LineNotes::default();
        notes.start(line, &CODE);
        notes.open.as_mut().unwrap().text = text.to_owned();
        notes
    }

    #[test]
    fn the_agent_is_told_the_file_the_line_and_what_is_there() {
        let mut notes = noted(1, " Make it 8 \n");
        let told = "`src/main.rs`, line 2, `let width = 5;`:\n\nMake it 8";
        assert_eq!(notes.send("src/main.rs", 7).as_deref(), Some(told));
        assert!(notes.open.is_none());
        assert!(notes.was_sent(7, 1) && !notes.was_sent(8, 1) && !notes.was_sent(7, 2));
    }

    #[test]
    fn nothing_is_sent_without_words() {
        let mut notes = noted(0, "  ");
        assert_eq!(notes.send("a.txt", 1), None);
        assert!(notes.open.is_some());
    }

    #[test]
    fn a_note_can_be_about_more_lines_in_either_direction() {
        let mut notes = noted(2, "Shorter");
        notes.reach(1, &CODE);
        assert_eq!(notes.open.as_ref().unwrap().lines(), 1..=2);
        notes.reach(90, &CODE);
        assert_eq!(notes.open.as_ref().unwrap().lines(), 2..=3);
        let told = "`a.rs`, lines 3 to 4, from `draw(width);`:\n\nShorter";
        assert_eq!(notes.send("a.rs", 1).as_deref(), Some(told));
    }

    #[test]
    fn another_line_keeps_what_was_written() {
        let mut notes = noted(1, "Rename it");
        notes.start(2, &CODE);
        let note = notes.open.unwrap();
        assert_eq!((note.lines(), note.text.as_str()), (2..=2, "Rename it"));
    }

    #[test]
    fn a_note_follows_its_line_when_the_file_changes() {
        let mut notes = noted(1, "Make it 8");
        let lines = |notes: &LineNotes| notes.open.as_ref().unwrap().lines();
        notes.follow(&["use a;", "", CODE[0], CODE[1], CODE[2], CODE[3]]);
        assert_eq!(lines(&notes), 3..=3);
        notes.follow(&["gone"]);
        assert_eq!(lines(&notes), 0..=0);
        notes.follow(&[]);
        assert_eq!(lines(&notes), 0..=0);
    }
}
