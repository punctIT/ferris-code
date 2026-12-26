use std::fs;
use std::path::{Path, PathBuf};

use crate::themes::format::{self, FILE};
use crate::themes::library::{built_in, shelf};

const DEEPEST: usize = 3;
const MOST_FILES: usize = 200;
const HEAVIEST: u64 = 256 * 1024 * 1024;
const TEXTS: [&str; 3] = ["toml", "md", "txt"];
const LONGEST_ID: usize = 48;

struct Item {
    from: PathBuf,
    to: PathBuf,
}

pub fn add(chosen: &Path, shelves: &Path) -> Result<String, String> {
    let chosen = match chosen.file_name() {
        Some(name) if name.eq_ignore_ascii_case(FILE) => chosen.parent().unwrap_or(chosen),
        _ => chosen,
    };
    shelf::read("new", chosen)?;
    if chosen.parent().is_some_and(|parent| same(parent, shelves)) {
        return Ok(name_of(chosen));
    }
    let id = free_id(shelves, &name_of(chosen));
    let place = shelves.join(&id);
    checked(&place, copy(chosen, &place))?;
    Ok(id)
}

pub(super) fn checked(place: &Path, made: Result<(), String>) -> Result<(), String> {
    let made = made.and_then(|()| shelf::read("new", place).map(|_| ()));
    if made.is_err() {
        let _ = fs::remove_dir_all(place);
    }
    made
}

pub(super) fn copy(theme: &Path, place: &Path) -> Result<(), String> {
    let mut items = Vec::new();
    let mut weight = 0;
    collect(theme, Path::new(""), DEEPEST, &mut items, &mut weight)?;
    let copied = items.iter().try_for_each(|item| {
        let to = place.join(&item.to);
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::copy(&item.from, to).map(|_| ())
    });
    copied.map_err(|_| "The theme can't be copied.".to_owned())
}

fn same(a: &Path, b: &Path) -> bool {
    a.canonicalize()
        .ok()
        .zip(b.canonicalize().ok())
        .is_some_and(|(a, b)| a == b)
}

fn name_of(folder: &Path) -> String {
    let name = folder.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn collect(
    folder: &Path,
    inside: &Path,
    deepest: usize,
    items: &mut Vec<Item>,
    weight: &mut u64,
) -> Result<(), String> {
    let entries = fs::read_dir(folder).map_err(|_| "This folder can't be read.".to_owned())?;
    for entry in entries.flatten() {
        let Ok(about) = entry.metadata() else {
            continue;
        };
        let (from, to) = (entry.path(), inside.join(entry.file_name()));
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if about.is_dir() && !hidden && deepest > 0 {
            collect(&from, &to, deepest - 1, items, weight)?;
        } else if about.is_file() && belongs(&from) {
            *weight += about.len();
            items.push(Item { from, to });
        }
        if items.len() > MOST_FILES || *weight > HEAVIEST {
            let most = HEAVIEST / 1024 / 1024;
            return Err(format!(
                "A theme can have at most {MOST_FILES} files and {most} MB."
            ));
        }
    }
    Ok(())
}

fn belongs(file: &Path) -> bool {
    let all = [&format::PICTURES[..], &format::FONTS, &TEXTS];
    all.iter().any(|endings| format::has_ending(file, endings))
}

pub(super) fn free_id(shelves: &Path, name: &str) -> String {
    let id = plain(name);
    let taken =
        |id: &str| shelves.join(id).exists() || built_in::all().iter().any(|theme| theme.id == id);
    if !taken(&id) {
        return id;
    }
    let numbered = (2..).map(|n| format!("{id}-{n}"));
    numbered.into_iter().find(|id| !taken(id)).unwrap_or(id)
}

fn plain(name: &str) -> String {
    let letters = name.chars().map(|c| match c {
        c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
        _ => '-',
    });
    let letters: String = letters.collect();
    let words = letters.split('-').filter(|word| !word.is_empty());
    let id = words.collect::<Vec<_>>().join("-");
    let id = id.chars().take(LONGEST_ID).collect::<String>();
    match id.as_str() {
        "" => "theme".into(),
        _ => id,
    }
}
