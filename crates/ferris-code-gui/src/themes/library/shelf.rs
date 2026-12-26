use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use crate::themes::Theme;
use crate::themes::format::{FILE, child};
use crate::themes::library::built_in;

const LONGEST_FILE: u64 = 256 * 1024;
const DEEPEST: usize = 3;
const MOST_FILES: usize = 400;
const NOTHING: &str = "There is no theme.toml here, and nothing in background or mascot.";

type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;

pub(super) struct Shelf {
    pub(super) id: String,
    pub(super) folder: PathBuf,
    pub(super) theme: Result<Arc<Theme>, String>,
    stamp: Stamp,
}

pub(super) fn look_in(folder: &Path, mut known: Vec<Shelf>) -> Vec<Shelf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let folders = entries
        .map(|entry| entry.path())
        .filter(|path| path.is_dir());
    let mut shelves: Vec<Shelf> = folders
        .filter_map(|folder| {
            let id = folder.file_name()?.to_str()?.to_owned();
            if id.starts_with('.') || built_in::all().iter().any(|theme| theme.id == id) {
                return None;
            }
            let stamp = stamp(&folder);
            let same = known
                .iter()
                .position(|shelf| shelf.id == id && shelf.stamp == stamp);
            Some(match same {
                Some(place) => known.swap_remove(place),
                None => Shelf {
                    theme: read(&id, &folder),
                    id,
                    folder,
                    stamp,
                },
            })
        })
        .collect();
    shelves.sort_by_key(|shelf| shelf.id.to_lowercase());
    shelves
}

pub(super) fn read(id: &str, folder: &Path) -> Result<Arc<Theme>, String> {
    let Some(file) = child(folder, FILE) else {
        let theme = Theme::read(id, "", Some(folder))?;
        let theme = theme.has_files().then(|| Arc::new(theme));
        return theme.ok_or_else(|| NOTHING.into());
    };
    let unreadable = |_| format!("{FILE} can't be read.");
    if fs::metadata(&file).map_err(unreadable)?.len() > LONGEST_FILE {
        return Err(format!("{FILE} is too long."));
    }
    let text = fs::read_to_string(&file).map_err(unreadable)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    Theme::read(id, text, Some(folder)).map(Arc::new)
}

fn stamp(folder: &Path) -> Stamp {
    let mut stamp = Stamp::new();
    add_to(&mut stamp, folder, DEEPEST);
    stamp.sort();
    stamp
}

fn add_to(stamp: &mut Stamp, folder: &Path, deepest: usize) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(about) = entry.metadata() else {
            continue;
        };
        if stamp.len() >= MOST_FILES {
            return;
        }
        if about.is_file() {
            stamp.push((entry.path(), about.len(), about.modified().ok()));
        } else if about.is_dir() && deepest > 0 {
            add_to(stamp, &entry.path(), deepest - 1);
        }
    }
}
