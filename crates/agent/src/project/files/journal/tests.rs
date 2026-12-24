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
