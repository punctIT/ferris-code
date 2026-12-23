mod reading;

use std::path::Path;

use crate::project::workspace::Boundary;
use crate::prompts::markdown::{FrontMatter, Shelf, shorten};
use crate::prompts::rules::reading::{Source, whole};

const MAIN: [&str; 3] = ["AGENTS.md", "CLAUDE.md", ".claude/CLAUDE.md"];
const LOCAL: &str = "CLAUDE.local.md";
const FOLDER: &str = ".claude/rules";
const PERSONAL: [(&str, &str); 2] = [(".agents", "AGENTS.md"), (".claude", "CLAUDE.md")];
const LEAST: usize = 1_500;
const MOST: usize = 24_000;
const MOST_FILES: usize = 100;
const DEEPEST: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    file: String,
    text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Scoped {
    file: String,
    paths: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    project: Vec<Rule>,
    scoped: Vec<Scoped>,
    personal: Option<Rule>,
}

impl Rules {
    pub fn find(project: Option<&Boundary>, home: Option<&Path>, most_tokens: u32) -> Self {
        let mut room = (most_tokens as usize / 4).clamp(LEAST, MOST);
        let mut rules = Self::default();
        if let Some(boundary) = project {
            rules.read_project(boundary, &mut room);
        }
        rules.personal = home.and_then(|home| personal(home, &mut room));
        rules
    }

    fn read_project(&mut self, boundary: &Boundary, room: &mut usize) {
        let source = &Source::new(boundary);
        let main = MAIN.iter().find_map(|file| rule(source, file, room));
        self.project.extend(main);
        self.project.extend(rule(source, LOCAL, room));
        for file in Shelf::Project(boundary).pages(FOLDER, DEEPEST, MOST_FILES) {
            let Some(text) = source.read(&file) else {
                continue;
            };
            let paths = FrontMatter::split(&text).0.list("paths", |c| c == ',');
            if paths.is_empty() {
                self.project.extend(rule(source, &file, room));
            } else {
                let paths = paths.join(", ");
                self.scoped.push(Scoped { file, paths });
            }
        }
    }

    pub fn text(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(rule) = &self.personal {
            parts.push(format!(
                "The user's own rules, for every project. When they disagree with the rules of this project, the project comes first:\n\n{}",
                rule.text
            ));
        }
        for rule in &self.project {
            parts.push(format!(
                "The project has its own rules in {}. Follow them:\n\n{}",
                rule.file, rule.text
            ));
        }
        if !self.scoped.is_empty() {
            let lines = self.scoped.iter();
            let lines = lines.map(|rule| format!("- {}: {}", rule.paths, rule.file));
            parts.push(format!(
                "Some files have rules of their own. Read the rules before you work on files that match:\n{}",
                lines.collect::<Vec<_>>().join("\n")
            ));
        }
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }
}

fn rule(source: &Source<'_>, file: &str, room: &mut usize) -> Option<Rule> {
    let text = whole(source, file)?;
    if *room == 0 {
        return None;
    }
    let text = shorten(&text, *room);
    *room = room.saturating_sub(text.len());
    Some(Rule {
        file: file.to_owned(),
        text,
    })
}

fn personal(home: &Path, room: &mut usize) -> Option<Rule> {
    PERSONAL.iter().find_map(|(folder, file)| {
        let boundary = Boundary::new(&home.join(folder)).ok()?;
        rule(&Source::new(&boundary), file, room)
    })
}

#[cfg(test)]
mod tests;
