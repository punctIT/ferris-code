use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::linux::folder::{self, Folder};
use crate::linux::seen::is_of_the_system;

const SAY_IT_IS_MISSING: [&str; 9] = [
    "no such file",
    "nonexistent",
    "can't cd to",
    "enoent",
    "not found",
    "notfound",
    "does not exist",
    "doesn't exist",
    "os error 2",
];
const QUOTES: [char; 3] = ['\'', '"', '`'];
const BETWEEN_WORDS: &str = "'\"`()<>|;&,=:";
const EMPTY_INSIDE: [&str; 2] = ["/", "/tmp"];

pub fn hides(command: &str, root: &Path, output: &str) -> bool {
    let missing: Vec<&str> = output.lines().filter(|line| is_told_in(line)).collect();
    if missing.is_empty() {
        return false;
    }
    let Ok(folder) = folder::prepare(root, false) else {
        return false;
    };
    let in_command = paths_in(command);
    let below = in_command.iter().map(|path| folder.root.join(path));
    let below = below.filter(|place| place.starts_with(&folder.root) && place.is_dir());
    let bases: Vec<PathBuf> = below.chain([folder.root.clone()]).collect();
    let shown = Shown::to_a_command_in(&folder);
    let named = missing.into_iter().flat_map(paths_in);
    let mut named = named.chain(in_command.iter().cloned());
    named.any(|path| bases.iter().any(|base| shown.lacks(&base.join(&path))))
}

fn is_told_in(line: &str) -> bool {
    let line = line.to_lowercase();
    SAY_IT_IS_MISSING.iter().any(|sign| line.contains(sign))
}

fn paths_in(text: &str) -> Vec<PathBuf> {
    let words = text.split(|c: char| c.is_whitespace() || BETWEEN_WORDS.contains(c));
    let quoted = QUOTES.iter().flat_map(|quote| {
        let parts = text.split(*quote).skip(1).step_by(2);
        parts.filter(|part| part.contains(' '))
    });
    let paths = words.chain(quoted).filter(|word| word.contains('/'));
    let home = env::home_dir();
    let paths = paths.map(|path| match (path.strip_prefix("~/"), &home) {
        (Some(below), Some(home)) => home.join(below),
        _ => PathBuf::from(path),
    });
    paths.collect()
}

struct Shown {
    places: Vec<PathBuf>,
    home: Option<PathBuf>,
}

impl Shown {
    fn to_a_command_in(folder: &Folder) -> Self {
        let around = &folder.around;
        let tools = around.tools.iter();
        let tools = tools.filter_map(|tool| fs::canonicalize(tool).ok());
        let home = around.real_home.as_ref();
        Self {
            places: tools.chain([folder.root.clone()]).collect(),
            home: home.and_then(|home| fs::canonicalize(home).ok()),
        }
    }

    fn lacks(&self, path: &Path) -> bool {
        if let Ok(there) = fs::canonicalize(path) {
            return !self.holds(&there);
        }
        let above = path.parent().map(fs::canonicalize);
        matches!(above, Some(Ok(above)) if !self.holds(&above))
    }

    fn holds(&self, place: &Path) -> bool {
        let mut shown = self.places.iter();
        shown.any(|shown| place.starts_with(shown) || shown.starts_with(place))
            || self.home.as_deref() == Some(place)
            || EMPTY_INSIDE.iter().any(|empty| place == Path::new(empty))
            || is_of_the_system(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::fake::TestFolder;

    #[test]
    fn a_file_that_only_the_sandbox_hides_is_told_from_one_that_is_gone() {
        let test = TestFolder::new("hidden");
        test.write("app/src/main.py", "");
        test.write("app/two words.txt", "");
        test.write("other/safe.txt", "");
        test.write("other/two words.txt", "");
        let app = test.path().join("app");
        let safe = test.path().join("other/safe.txt");
        let safe = safe.to_string_lossy();
        let hidden = [
            (
                "cat x",
                "cat: ../other/safe.txt: No such file or directory".to_owned(),
            ),
            (
                "make",
                "sh: 1: cannot create ../other/new.txt: Directory nonexistent".into(),
            ),
            ("make", "sh: 1: cd: can't cd to ../other".into()),
            (
                "node a.js",
                format!("Error: ENOENT: no such file or directory, open '{safe}'"),
            ),
            (
                "make",
                "[Errno 2] No such file or directory: '../other/two words.txt'".into(),
            ),
            ("run --with ../other/safe.txt", "Error: not found".into()),
            (
                "cat x",
                "cat: /var/log/ferris.log: No such file or directory".into(),
            ),
            (
                "cd src/ && cat ../../other/safe.txt",
                "cat: ../../other/safe.txt: No such file or directory".into(),
            ),
        ];
        for (command, output) in &hidden {
            assert!(hides(command, &app, output), "{command}: {output}");
        }
        let gone = [
            ("cat gone.txt", "cat: gone.txt: No such file or directory"),
            (
                "cat src/gone.txt",
                "cat: src/gone.txt: No such file or directory",
            ),
            (
                "cat ../gone/a.txt",
                "cat: ../gone/a.txt: No such file or directory",
            ),
            (
                "make",
                "/usr/bin/ld: cannot find -lz: No such file or directory",
            ),
            (
                "cat /tmp/no-such-file.txt",
                "cat: /tmp/no-such-file.txt: No such file or directory",
            ),
            ("curl http://localhost:1/", "404 page not found"),
            ("cat ../other/safe.txt", "a test failed"),
        ];
        for (command, output) in gone {
            assert!(!hides(command, &app, output), "{command}: {output}");
        }
    }
}
