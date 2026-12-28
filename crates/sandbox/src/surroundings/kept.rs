use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::FERRIS_FOLDER;

pub const GIT: &str = ".git";
const NEVER_CHANGED: [&str; 5] = [GIT, FERRIS_FOLDER, ".claude", ".idea", ".vscode"];

pub fn kept_in(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut kept = Vec::new();
    for name in NEVER_CHANGED {
        let place = root.join(name);
        let Ok(known) = fs::symlink_metadata(&place) else {
            continue;
        };
        if known.is_symlink() {
            return Err(io::Error::other(format!("{name} leads somewhere else")));
        }
        kept.push(place);
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::fake::TestFolder;

    #[test]
    fn what_starts_programs_later_is_kept_when_it_is_there() {
        let test = TestFolder::new("kept");
        test.write("app/.git/config", "");
        test.write("app/.vscode/tasks.json", "");
        let app = test.path().join("app");
        let kept = kept_in(&app).unwrap();
        assert_eq!(kept, [app.join(GIT), app.join(".vscode")]);
    }
}
