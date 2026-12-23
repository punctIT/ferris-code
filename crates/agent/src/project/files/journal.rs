use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use common::FileChange;
use serde::{Deserialize, Serialize};

use crate::project::files::{Fingerprint, diff};

const INDEX: &str = "changes.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Before {
    copy: u64,
    fingerprint: Fingerprint,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    turn: u64,
    path: PathBuf,
    name: String,
    before: Option<Before>,
    after: Fingerprint,
    folders: Vec<PathBuf>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Pages {
    copies: u64,
    entries: Vec<Entry>,
    totals: BTreeMap<String, (u32, u32)>,
    #[serde(skip)]
    in_memory: HashMap<u64, Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct Journal {
    folder: Option<PathBuf>,
    pages: Mutex<Pages>,
}

pub struct Write<'a> {
    pub turn: u64,
    pub path: &'a Path,
    pub name: &'a str,
    pub expected: Option<Fingerprint>,
    pub bytes: &'a [u8],
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Undone {
    pub restored: Vec<String>,
    pub left_alone: Vec<String>,
}

impl Journal {
    pub fn open(folder: Option<PathBuf>) -> Self {
        let index = folder.as_ref().map(|folder| folder.join(INDEX));
        let pages = index.and_then(|index| fs::read(index).ok());
        let pages = pages.and_then(|bytes| serde_json::from_slice(&bytes).ok());
        Self {
            folder,
            pages: Mutex::new(pages.unwrap_or_default()),
        }
    }

    fn pages(&self) -> MutexGuard<'_, Pages> {
        self.pages.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn write(&self, write: &Write<'_>) -> Result<Fingerprint, String> {
        let mut pages = self.pages();
        let old = content(write.path).map_err(|err| format!("This file can't be read: {err}."))?;
        let now = old.as_deref().map(Fingerprint::of);
        if now != write.expected {
            return Err("This file has just changed. Read it again.".into());
        }
        let after = Fingerprint::of(write.bytes);
        let going_on = pages
            .entries
            .iter()
            .rposition(|entry| entry.path == write.path)
            .filter(|i| {
                let entry = &pages.entries[*i];
                entry.turn == write.turn && Some(entry.after) == now
            });
        let mut copy = None;
        if going_on.is_none()
            && let (Some(old), Some(fingerprint)) = (&old, now)
        {
            let number = self
                .keep(&mut pages, old)
                .map_err(|err| format!("The file can't be saved for undo: {err}."))?;
            copy = Some(Before {
                copy: number,
                fingerprint,
            });
        }
        let folders = put(write.path, write.bytes).map_err(|err| {
            if let Some(before) = copy {
                self.discard(&mut pages, before.copy);
            }
            format!("This file can't be written: {err}.")
        })?;
        match going_on {
            Some(i) => pages.entries[i].after = after,
            None => pages.entries.push(Entry {
                turn: write.turn,
                path: write.path.to_owned(),
                name: write.name.to_owned(),
                before: copy,
                after,
                folders,
            }),
        }
        self.count(&mut pages, write.path, Some(write.bytes));
        self.save(&pages);
        Ok(after)
    }

    pub fn undo(&self, turn: u64) -> Undone {
        let mut pages = self.pages();
        let mut undone = Undone::default();
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in pages.entries.iter().filter(|entry| entry.turn >= turn) {
            if !paths.contains(&entry.path) {
                paths.push(entry.path.clone());
            }
        }
        for path in paths {
            let (gone, kept): (Vec<Entry>, Vec<Entry>) = std::mem::take(&mut pages.entries)
                .into_iter()
                .partition(|entry| entry.path == path && entry.turn >= turn);
            pages.entries = kept;
            let name = gone[0].name.clone();
            if self.put_back(&pages, &path, &gone).is_some() {
                for before in gone.iter().filter_map(|entry| entry.before) {
                    self.discard(&mut pages, before.copy);
                }
                let now = content(&path).ok().flatten();
                self.count(&mut pages, &path, now.as_deref());
                undone.restored.push(name);
            } else {
                pages.entries.extend(gone);
                pages.entries.sort_by_key(|entry| entry.turn);
                undone.left_alone.push(name);
            }
        }
        self.save(&pages);
        undone
    }

    fn put_back(&self, pages: &Pages, path: &Path, chain: &[Entry]) -> Option<()> {
        let (first, last) = (chain.first()?, chain.last()?);
        let unbroken = chain.windows(2).all(|pair| {
            let before = pair[1].before.map(|before| before.fingerprint);
            before == Some(pair[0].after)
        });
        let now = content(path).ok()?.as_deref().map(Fingerprint::of);
        if !unbroken || now != Some(last.after) {
            return None;
        }
        match first.before {
            Some(before) => fs::write(path, self.copy(pages, before.copy)?).ok()?,
            None => {
                fs::remove_file(path).ok()?;
                for folder in first.folders.iter().rev() {
                    let _ = fs::remove_dir(folder);
                }
            }
        }
        Some(())
    }

    fn count(&self, pages: &mut Pages, path: &Path, now: Option<&[u8]>) {
        let Some(first) = pages.entries.iter().find(|entry| entry.path == path) else {
            let left: Vec<&String> = pages.entries.iter().map(|entry| &entry.name).collect();
            let gone: Vec<String> = pages
                .totals
                .keys()
                .filter(|name| !left.contains(name))
                .cloned()
                .collect();
            for name in gone {
                pages.totals.remove(&name);
            }
            return;
        };
        let name = first.name.clone();
        let old = first
            .before
            .and_then(|before| self.copy(pages, before.copy));
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        let old = old.as_deref().map(text).unwrap_or_default();
        let changed = diff(&old, &now.map(text).unwrap_or_default());
        pages.totals.insert(name, (changed.added, changed.removed));
    }

    pub fn changes(&self) -> Vec<FileChange> {
        let pages = self.pages();
        let totals = pages.totals.iter();
        totals
            .map(|(path, (added, removed))| FileChange {
                path: path.clone(),
                added: *added,
                removed: *removed,
            })
            .collect()
    }

    pub fn turns(&self) -> Vec<(u64, u32)> {
        let pages = self.pages();
        let mut files: BTreeMap<u64, Vec<&Path>> = BTreeMap::new();
        for entry in &pages.entries {
            let paths = files.entry(entry.turn).or_default();
            if !paths.contains(&entry.path.as_path()) {
                paths.push(&entry.path);
            }
        }
        let count = |paths: Vec<&Path>| u32::try_from(paths.len()).unwrap_or(u32::MAX);
        files
            .into_iter()
            .map(|(t, paths)| (t, count(paths)))
            .collect()
    }

    fn keep(&self, pages: &mut Pages, bytes: &[u8]) -> io::Result<u64> {
        let number = pages.copies + 1;
        match &self.folder {
            Some(folder) => {
                fs::create_dir_all(folder)?;
                fs::write(folder.join(number.to_string()), bytes)?;
            }
            None => {
                pages.in_memory.insert(number, bytes.to_vec());
            }
        }
        pages.copies = number;
        Ok(number)
    }

    fn copy(&self, pages: &Pages, number: u64) -> Option<Vec<u8>> {
        match &self.folder {
            Some(folder) => fs::read(folder.join(number.to_string())).ok(),
            None => pages.in_memory.get(&number).cloned(),
        }
    }

    fn discard(&self, pages: &mut Pages, number: u64) {
        match &self.folder {
            Some(folder) => {
                let _ = fs::remove_file(folder.join(number.to_string()));
            }
            None => {
                pages.in_memory.remove(&number);
            }
        }
    }

    fn save(&self, pages: &Pages) {
        let Some(folder) = &self.folder else {
            return;
        };
        let fresh = folder.join(format!("{INDEX}.new"));
        let saved = fs::create_dir_all(folder)
            .and_then(|()| Ok(serde_json::to_vec(pages)?))
            .and_then(|bytes| fs::write(&fresh, bytes))
            .and_then(|()| fs::rename(&fresh, folder.join(INDEX)));
        if saved.is_err() {
            let _ = fs::remove_file(fresh);
        }
    }
}

fn content(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn put(path: &Path, bytes: &[u8]) -> io::Result<Vec<PathBuf>> {
    let mut missing: Vec<PathBuf> = path
        .ancestors()
        .skip(1)
        .take_while(|folder| !folder.exists())
        .map(Path::to_owned)
        .collect();
    missing.reverse();
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, bytes)?;
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::TestFolder;

    struct Desk {
        folder: TestFolder,
        journal: Journal,
    }

    impl Desk {
        fn new(name: &str) -> Self {
            let folder = TestFolder::new(name);
            let journal = Journal::open(Some(folder.path().join("journal")));
            Self { folder, journal }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.folder.path().join(name)
        }

        fn read(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.path(name)).ok()
        }

        fn write(&self, turn: u64, name: &str, text: &str) {
            let path = self.path(name);
            let expected = content(&path).unwrap().as_deref().map(Fingerprint::of);
            let write = Write {
                turn,
                path: &path,
                name,
                expected,
                bytes: text.as_bytes(),
            };
            self.journal.write(&write).unwrap();
        }

        fn undo(&self, turn: u64) -> (Vec<String>, Vec<String>) {
            let undone = self.journal.undo(turn);
            (undone.restored, undone.left_alone)
        }
    }

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn a_turn_is_undone_with_everything_after_it() {
        let desk = Desk::new("journal-turns");
        desk.folder.write("a.txt", "one\n");
        desk.write(1, "a.txt", "two\n");
        desk.write(3, "a.txt", "three\n");
        desk.write(3, "a.txt", "three\nfour\n");
        desk.write(3, "new/deep/b.txt", "b\n");
        assert_eq!(desk.journal.turns(), [(1, 1), (3, 2)]);
        let counts: Vec<_> = desk.journal.changes().into_iter().collect();
        assert_eq!((counts[0].added, counts[0].removed), (2, 1));
        assert_eq!(
            (counts[1].path.as_str(), counts[1].added),
            ("new/deep/b.txt", 1)
        );

        let desk = Desk {
            journal: Journal::open(Some(desk.path("journal"))),
            folder: desk.folder,
        };
        assert_eq!(
            desk.undo(3),
            (names(&["a.txt", "new/deep/b.txt"]), names(&[]))
        );
        assert_eq!(desk.read("a.txt").as_deref(), Some("two\n"));
        assert!(!desk.path("new").exists());
        let counts = desk.journal.changes();
        assert_eq!(counts.len(), 1);
        assert_eq!((counts[0].added, counts[0].removed), (1, 1));
        assert_eq!(desk.undo(1), (names(&["a.txt"]), names(&[])));
        assert_eq!(desk.read("a.txt").as_deref(), Some("one\n"));
        assert!(desk.journal.changes().is_empty() && desk.journal.turns().is_empty());
        let left = fs::read_dir(desk.path("journal")).unwrap().count();
        assert_eq!(left, 1);
    }

    #[test]
    fn what_others_changed_is_left_alone() {
        let desk = Desk::new("journal-others");
        desk.folder.write("mine.txt", "one");
        desk.folder.write("between.txt", "one");
        desk.write(1, "mine.txt", "two");
        desk.write(1, "between.txt", "two");
        desk.write(1, "gone.txt", "new");
        desk.folder.write("mine.txt", "written by me");
        desk.folder.write("between.txt", "written by me");
        desk.write(1, "between.txt", "written by me and the agent");
        fs::remove_file(desk.path("gone.txt")).unwrap();
        let all = names(&["mine.txt", "between.txt", "gone.txt"]);
        assert_eq!(desk.undo(1), (names(&[]), all));
        assert_eq!(desk.read("mine.txt").as_deref(), Some("written by me"));
        let between = desk.read("between.txt");
        assert_eq!(between.as_deref(), Some("written by me and the agent"));
        assert_eq!(desk.journal.turns(), [(1, 3)]);
    }

    #[test]
    fn a_file_that_just_changed_is_not_written_over() {
        let desk = Desk::new("journal-late");
        desk.folder.write("a.txt", "new");
        let path = desk.path("a.txt");
        for expected in [Some(Fingerprint::of(b"old")), None] {
            let write = Write {
                turn: 1,
                path: &path,
                name: "a.txt",
                expected,
                bytes: b"mine",
            };
            assert!(desk.journal.write(&write).is_err());
        }
        assert_eq!(desk.read("a.txt").as_deref(), Some("new"));
        assert!(desk.journal.turns().is_empty());
    }

    #[test]
    fn it_works_without_a_folder_of_its_own() {
        let mut desk = Desk::new("journal-memory");
        desk.journal = Journal::open(None);
        desk.folder.write("a.txt", "one");
        desk.write(1, "a.txt", "two");
        assert_eq!(desk.undo(1), (names(&["a.txt"]), names(&[])));
        assert_eq!(desk.read("a.txt").as_deref(), Some("one"));
    }
}
