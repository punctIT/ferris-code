use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use common::SkillOrigin;

use crate::markdown::FrontMatter;
use crate::skills::Skill;
use crate::workspace::Boundary;

const SKILLS: [&str; 2] = [".agents/skills", ".claude/skills"];
const COMMANDS: &str = ".claude/commands";
const MAIN_FILE: &str = "SKILL.md";
const BIGGEST_FILE: u64 = 256 * 1024;
const MOST: usize = 200;
const LONGEST_NAME: usize = 64;
const LONGEST_DESCRIPTION: usize = 1536;

pub fn personal(home: &Path) -> Vec<Skill> {
    let place = |path: &str| Some(home.join(path));
    all(&place, SkillOrigin::Personal)
}

pub fn of_project(boundary: &Boundary) -> Vec<Skill> {
    let place = |path: &str| {
        let place = boundary.locate(path).ok()?;
        place.inside.then_some(place.path)
    };
    all(&place, SkillOrigin::Project)
}

type Place<'a> = &'a dyn Fn(&str) -> Option<PathBuf>;

fn all(place: Place<'_>, origin: SkillOrigin) -> Vec<Skill> {
    let mut found = Vec::new();
    for root in SKILLS {
        for name in names(place, root) {
            let path = format!("{root}/{name}/{MAIN_FILE}");
            found.extend(place(&path).and_then(|file| skill(file, &name, true, origin)));
        }
    }
    for (name, path) in commands(place) {
        found.extend(place(&path).and_then(|file| skill(file, &name, false, origin)));
    }
    found.truncate(MOST);
    found
}

fn commands(place: Place<'_>) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for name in names(place, COMMANDS) {
        let path = format!("{COMMANDS}/{name}");
        if let Some(command) = name.strip_suffix(".md") {
            found.push((command.to_owned(), path));
            continue;
        }
        for inside in names(place, &path) {
            if let Some(command) = inside.strip_suffix(".md") {
                found.push((format!("{name}:{command}"), format!("{path}/{inside}")));
            }
        }
    }
    found
}

fn names(place: Place<'_>, folder: &str) -> Vec<String> {
    let folder = place(folder).and_then(|folder| fs::read_dir(folder).ok());
    let entries = folder.into_iter().flatten().flatten().take(2 * MOST);
    let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
    let mut names: Vec<String> = names.filter(|name| !name.starts_with('.')).collect();
    names.sort();
    names
}

fn skill(file: PathBuf, name: &str, has_folder: bool, origin: SkillOrigin) -> Option<Skill> {
    let text = read(&file)?;
    let (head, body) = FrontMatter::split(&text);
    let named = head.text("name").filter(|_| has_folder);
    let name = named.filter(|name| fits(name)).unwrap_or(name.to_owned());
    if !fits(&name) || body.trim().is_empty() {
        return None;
    }
    let said = [head.text("description"), head.text("when_to_use")];
    let mut description = said.into_iter().flatten().collect::<Vec<_>>().join(" ");
    if description.is_empty() {
        description = first_words(body);
    }
    description.truncate(description.floor_char_boundary(LONGEST_DESCRIPTION));
    Some(Skill {
        name,
        description,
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

fn read(file: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    let file = File::open(file).ok()?;
    file.take(BIGGEST_FILE + 1).read_to_end(&mut bytes).ok()?;
    let small = bytes.len() as u64 <= BIGGEST_FILE;
    String::from_utf8(bytes).ok().filter(|_| small)
}

fn fits(name: &str) -> bool {
    let known = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.');
    !name.is_empty() && name.chars().count() <= LONGEST_NAME && name.chars().all(known)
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
