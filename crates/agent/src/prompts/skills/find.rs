use std::path::PathBuf;

use common::Origin;

use crate::prompts::markdown::{FrontMatter, Shelf, first_bytes, is_name};
use crate::prompts::skills::Skill;

const SKILLS: [&str; 2] = [".agents/skills", ".claude/skills"];
const COMMANDS: &str = ".claude/commands";
const MAIN_FILE: &str = "SKILL.md";
const MOST: usize = 200;
const LONGEST_DESCRIPTION: usize = 1536;

pub fn on(shelf: Shelf<'_>) -> Vec<Skill> {
    let mut found = Vec::new();
    for root in SKILLS {
        for name in shelf.names(root) {
            let page = shelf.read(&format!("{root}/{name}/{MAIN_FILE}"));
            found.extend(page.and_then(|page| skill(page, &name, true, shelf.origin())));
        }
    }
    for (name, path) in commands(shelf) {
        let page = shelf.read(&path);
        found.extend(page.and_then(|page| skill(page, &name, false, shelf.origin())));
    }
    found.truncate(MOST);
    found
}

fn commands(shelf: Shelf<'_>) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for name in shelf.names(COMMANDS) {
        let path = format!("{COMMANDS}/{name}");
        if let Some(command) = name.strip_suffix(".md") {
            found.push((command.to_owned(), path));
            continue;
        }
        for inside in shelf.names(&path) {
            if let Some(command) = inside.strip_suffix(".md") {
                found.push((format!("{name}:{command}"), format!("{path}/{inside}")));
            }
        }
    }
    found
}

pub fn built_in(text: &str) -> Option<Skill> {
    let name = FrontMatter::split(text).0.text("name")?;
    read((None, text), &name, false, Origin::BuiltIn)
}

fn skill(
    (file, text): (PathBuf, String),
    name: &str,
    has_folder: bool,
    origin: Origin,
) -> Option<Skill> {
    read((Some(file), &text), name, has_folder, origin)
}

fn read(
    (file, text): (Option<PathBuf>, &str),
    name: &str,
    has_folder: bool,
    origin: Origin,
) -> Option<Skill> {
    let (head, body) = FrontMatter::split(text);
    let named = head.text("name").filter(|_| has_folder);
    let name = named
        .filter(|name| is_name(name))
        .unwrap_or(name.to_owned());
    if !is_name(&name) || body.trim().is_empty() {
        return None;
    }
    let said = [head.text("description"), head.text("when_to_use")];
    let mut description = said.into_iter().flatten().collect::<Vec<_>>().join(" ");
    if description.is_empty() {
        description = first_words(body);
    }
    Some(Skill {
        name,
        description: first_bytes(&description, LONGEST_DESCRIPTION).to_owned(),
        hint: head.text("argument-hint"),
        origin,
        file,
        has_folder,
        for_user: head.flag("user-invocable", true),
        for_model: !head.flag("disable-model-invocation", false),
        arguments: head.list("arguments", |c| c == ',' || c.is_whitespace()),
        body: body.to_owned(),
    })
}

fn first_words(body: &str) -> String {
    let mut lines = body.lines().map(str::trim).filter(|line| !line.is_empty());
    let first = lines.next().unwrap_or_default();
    let words = first.trim_start_matches('#').trim();
    match lines.next() {
        Some(next) if first.starts_with('#') && !next.starts_with('#') => next.to_owned(),
        _ => words.to_owned(),
    }
}
