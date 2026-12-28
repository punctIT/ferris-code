use crate::web::reading::html::tokens::Tag;
use crate::web::reading::html::writer::Writer;

pub(super) fn language(tag: &Tag) -> Option<String> {
    let mut names = tag.get("class")?.split_whitespace();
    let found = names.find_map(|name| {
        let starts = ["language-", "lang-", "highlight-source-", "highlight-"];
        starts.iter().find_map(|start| name.strip_prefix(start))
    });
    let is_name = |c: char| c.is_ascii_alphanumeric() || "+#-".contains(c);
    let found = found.filter(|name| name.len() < 20 && name.chars().all(is_name))?;
    Some(found.to_owned())
}

impl Writer {
    pub(super) fn end_ticks(&mut self) {
        let Some(start) = self.ticks.take() else {
            return;
        };
        let shown = self.out.get(start..).unwrap_or_default();
        if !shown.trim().is_empty() && !shown.contains(['\n', '`']) {
            self.out.insert(start, '`');
            self.out.push('`');
        }
    }

    pub(super) fn open_in_code(&mut self, tag: &Tag) {
        let Some(code) = &mut self.code else {
            return;
        };
        match tag.name.as_str() {
            "pre" => code.depth += 1,
            "br" => self.out.push('\n'),
            "tr" | "div" if self.out.len() > code.start && !self.out.ends_with('\n') => {
                self.out.push('\n');
            }
            _ if code.language.is_empty() => code.language = language(tag).unwrap_or_default(),
            _ => {}
        }
    }

    pub(super) fn close_in_code(&mut self, name: &str) {
        let Some(code) = self.code.as_mut().filter(|_| name == "pre") else {
            return;
        };
        code.depth -= 1;
        if code.depth == 0 {
            self.end_code();
        }
    }

    pub(super) fn end_code(&mut self) {
        let Some(code) = self.code.take() else {
            return;
        };
        let written = self.out.get(code.start..).unwrap_or_default();
        let written = written.trim_matches('\n').trim_end().to_owned();
        self.out.truncate(code.start);
        self.fresh = written.is_empty();
        if !written.is_empty() {
            let fence = if written.contains("```") {
                "~~~"
            } else {
                "```"
            };
            self.out += &format!("{fence}{}\n{written}\n{fence}", code.language);
        }
        self.new_line(2);
    }
}
