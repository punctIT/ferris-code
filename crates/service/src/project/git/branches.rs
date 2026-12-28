use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use common::Repository;

const HEADS: &str = "refs/heads/";

pub fn read(folder: &Path) -> Option<Repository> {
    if !folder.is_absolute() {
        return None;
    }
    let root = folder.ancestors().find(|f| f.join(".git").exists())?;
    let git = git_dir(root)?;
    let shared =
        text(&git.join("commondir")).map_or_else(|| git.clone(), |common| git.join(common.trim()));
    let branch = head(&git);
    let mut branches = BTreeSet::new();
    loose(&shared.join(HEADS), "", &mut branches);
    packed(&shared, &mut branches);
    branches.extend(branch.clone());
    Some(Repository {
        root: root.to_string_lossy().into_owned(),
        branch,
        branches: branches.into_iter().collect(),
    })
}

pub fn current(folder: &Path) -> Option<String> {
    let root = folder.ancestors().find(|f| f.join(".git").exists())?;
    head(&git_dir(root)?)
}

fn text(file: &Path) -> Option<String> {
    let is_file = fs::metadata(file).is_ok_and(|known| known.is_file());
    is_file.then(|| fs::read_to_string(file).ok()).flatten()
}

fn git_dir(root: &Path) -> Option<PathBuf> {
    let git = root.join(".git");
    if git.is_dir() {
        return Some(git);
    }
    let link = text(&git)?;
    Some(root.join(link.strip_prefix("gitdir:")?.trim()))
}

fn head(git: &Path) -> Option<String> {
    let head = text(&git.join("HEAD"))?;
    let name = head.trim().strip_prefix("ref: ")?.strip_prefix(HEADS)?;
    (!name.starts_with('.')).then(|| name.to_owned())
}

fn loose(dir: &Path, prefix: &str, found: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            loose(&entry.path(), &format!("{name}/"), found);
        } else if !name.ends_with(".lock") {
            found.insert(name);
        }
    }
}

fn packed(git: &Path, found: &mut BTreeSet<String>) {
    let refs = text(&git.join("packed-refs")).unwrap_or_default();
    found.extend(
        refs.lines()
            .filter_map(|line| line.split_once(' ')?.1.strip_prefix(HEADS))
            .map(str::to_owned),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            let path = std::env::temp_dir().join(format!("ferris-code-git-{id}-{name}"));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_every_branch_from_a_subfolder() {
        let f = Folder::new("branches");
        f.write(".git/HEAD", "ref: refs/heads/feature/menus\n");
        f.write(".git/refs/heads/main", "1");
        f.write(".git/refs/heads/feature/menus", "2");
        f.write(
            ".git/packed-refs",
            "# pack-refs\n3 refs/heads/old\n4 refs/tags/v1\n5 refs/heads/main\n",
        );
        f.write("src/lib.rs", "");
        let repo = read(&f.0.join("src")).unwrap();
        assert_eq!(Path::new(&repo.root), f.0);
        assert_eq!(repo.branch.as_deref(), Some("feature/menus"));
        assert_eq!(repo.branches, ["feature/menus", "main", "old"]);
    }

    #[test]
    fn follows_a_worktree_to_its_repository() {
        let f = Folder::new("worktree");
        f.write("main/.git/refs/heads/main", "1");
        f.write("main/.git/worktrees/side/HEAD", "ref: refs/heads/side\n");
        f.write("main/.git/worktrees/side/commondir", "../..\n");
        f.write("side/.git", "gitdir: ../main/.git/worktrees/side\n");
        let repo = read(&f.0.join("side")).unwrap();
        assert_eq!(repo.branch.as_deref(), Some("side"));
        assert_eq!(repo.branches, ["main", "side"]);
    }

    #[test]
    fn only_full_paths_are_read() {
        let f = Folder::new("relative");
        f.write(".git/HEAD", "ref: refs/heads/main\n");
        assert!(read(&f.0).is_some());
        assert_eq!(read(Path::new("projects/ferris-code")), None);
    }

    #[test]
    fn a_detached_head_has_no_branch() {
        let f = Folder::new("detached");
        f.write(".git/HEAD", "0123456789abcdef\n");
        assert_eq!(read(&f.0).unwrap().branch, None);
    }
}
