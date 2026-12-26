use std::ops::Range;

pub(super) const TOP: &str = "";

pub(super) struct Page(Vec<String>);

impl Page {
    pub(super) fn of(text: &str) -> Self {
        Self(text.lines().map(str::to_owned).collect())
    }

    pub(super) fn text(&self) -> String {
        self.0.join("\n") + "\n"
    }

    pub(super) fn has(&self, part: &str, key: &str) -> bool {
        self.line_of(part, key).is_some()
    }

    pub(super) fn say(&mut self, part: &str, key: &str, value: &str) {
        self.set(part, key, &toml::Value::from(value).to_string());
    }

    pub(super) fn set(&mut self, part: &str, key: &str, value: &str) {
        let line = format!("{key} = {value}");
        if let Some(known) = self.line_of(part, key) {
            self.0[known] = line;
            return;
        }
        match self.lines_of(part) {
            Some(lines) => {
                let filled = |at: &usize| !self.0[*at].trim().is_empty();
                let last = lines.clone().rev().find(filled);
                self.0.insert(last.map_or(lines.start, |at| at + 1), line);
            }
            None => {
                if self.0.last().is_some_and(|line| !line.trim().is_empty()) {
                    self.0.push(String::new());
                }
                self.0.extend([format!("[{part}]"), line]);
            }
        }
    }

    pub(super) fn forget(&mut self, part: &str, keys: &[&str]) {
        for key in keys {
            if let Some(line) = self.line_of(part, key) {
                self.0.remove(line);
            }
        }
    }

    pub(super) fn forget_part(&mut self, part: &str) {
        if let Some(lines) = self.lines_of(part) {
            self.0.drain(lines.start - 1..lines.end);
        }
    }

    fn line_of(&self, part: &str, key: &str) -> Option<usize> {
        let mut lines = self.lines_of(part)?;
        lines.find(|at| {
            let line = self.0[*at].split_once('=');
            line.is_some_and(|(name, _)| name.trim() == key)
        })
    }

    fn lines_of(&self, part: &str) -> Option<Range<usize>> {
        let start = match part {
            TOP => 0,
            _ => 1 + self.0.iter().position(|line| header(line) == Some(part))?,
        };
        let after = self.0[start..].iter();
        let length = after.take_while(|line| header(line).is_none()).count();
        Some(start..start + length)
    }
}

fn header(line: &str) -> Option<&str> {
    let (part, _) = line.trim_start().strip_prefix('[')?.split_once(']')?;
    Some(part.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "name = \"A\"\n\n[dark]\nbg = \"#111\" # night\naccent = \"#222\"\n\n[mascot]\nidle = [\n  \"a.gif\",\n]\n\n[text]\nsize = 100";

    #[test]
    fn a_line_is_changed_where_it_stands() {
        let mut page = Page::of(TEXT);
        page.say(TOP, "name", "My \"A\"");
        page.say("dark", "accent", "#333");
        page.set("text", "size", "110");
        let text = page.text();
        assert!(text.starts_with("name = 'My \"A\"'\n\n[dark]\nbg = \"#111\" # night\n"));
        assert!(text.contains("accent = \"#333\"\n\n[mascot]"));
        assert!(text.ends_with("[text]\nsize = 110\n"));
        assert!(text.parse::<toml::Table>().is_ok());
    }

    #[test]
    fn what_is_missing_is_added_to_its_part() {
        let mut page = Page::of(TEXT);
        page.set("dark", "text", "\"#EEE\"");
        page.say(TOP, "author", "B");
        page.say("background", "scene", "none");
        let table: toml::Table = page.text().parse().unwrap();
        assert_eq!(table["dark"]["text"].as_str(), Some("#EEE"));
        assert_eq!(table["author"].as_str(), Some("B"));
        assert_eq!(table["background"]["scene"].as_str(), Some("none"));
        assert!(page.has("mascot", "idle") && !page.has("mascot", "held"));
        let mut empty = Page::of("");
        empty.say(TOP, "name", "New");
        empty.say("mascot", "name", "Buddy");
        assert_eq!(
            empty.text(),
            "name = \"New\"\n\n[mascot]\nname = \"Buddy\"\n"
        );
    }

    #[test]
    fn lines_and_parts_can_be_left_out() {
        let mut page = Page::of(TEXT);
        page.forget("dark", &["accent", "text"]);
        page.forget_part("mascot");
        page.forget_part("light");
        let table: toml::Table = page.text().parse().unwrap();
        assert!(!page.has("dark", "accent") && page.has("dark", "bg"));
        assert!(table.get("mascot").is_none());
        assert_eq!(table["text"]["size"].as_integer(), Some(100));
    }
}
