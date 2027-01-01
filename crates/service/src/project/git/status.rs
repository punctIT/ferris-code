use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use common::{GitChange, GitFile, GitState};

use crate::project::git::branches;
use crate::project::git::program::Git;
use crate::project::git::remote::Remote;

pub const MOST_FILES: usize = 500;
const LONGEST_COUNTED: u64 = 1024 * 1024;
const NOTHING: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const STATUS: [&str; 9] = [
    "status",
    "--porcelain=v2",
    "--branch",
    "-z",
    "--untracked-files=all",
    "--no-renames",
    "--ignore-submodules=dirty",
    "--",
    ".",
];

#[derive(Default)]
pub struct Status {
    pub born: bool,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<Changed>,
}

pub struct Changed {
    pub path: String,
    pub change: GitChange,
    pub tracked: bool,
}

pub fn status(git: &Git) -> Result<Status, String> {
    let above = git.text(&["rev-parse", "--show-prefix"])?;
    let told = git.run(&STATUS)?;
    Ok(parsed(&String::from_utf8_lossy(&told), &above))
}

fn parsed(told: &str, above: &str) -> Status {
    let mut status = Status {
        born: true,
        ..Status::default()
    };
    for line in told.split('\0') {
        let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
        let found = match kind {
            "#" => {
                status.learn(rest);
                None
            }
            "1" => changed(rest, 7),
            "u" => rest.splitn(10, ' ').last().map(|path| Changed {
                path: path.to_owned(),
                change: GitChange::Conflict,
                tracked: true,
            }),
            "?" => Some(Changed {
                path: rest.to_owned(),
                change: GitChange::New,
                tracked: false,
            }),
            _ => None,
        };
        status.files.extend(found.map(|found| Changed {
            path: found.path.strip_prefix(above).unwrap_or(&found.path).into(),
            ..found
        }));
    }
    status.files.sort_by(|a, b| a.path.cmp(&b.path));
    status
}

fn changed(rest: &str, before_path: usize) -> Option<Changed> {
    let path = rest.splitn(before_path + 1, ' ').nth(before_path)?;
    let letters = rest.get(..2)?;
    let change = if letters.ends_with('D') || letters.starts_with('D') {
        GitChange::Deleted
    } else if letters.starts_with('A') {
        GitChange::New
    } else {
        GitChange::Edited
    };
    Some(Changed {
        path: path.to_owned(),
        change,
        tracked: true,
    })
}

impl Status {
    fn learn(&mut self, told: &str) {
        match told.split_once(' ') {
            Some(("branch.oid", id)) => self.born = id != "(initial)",
            Some(("branch.upstream", name)) => self.upstream = Some(name.to_owned()),
            Some(("branch.ab", counts)) => {
                let mut counts = counts.split(' ').map(|count| count[1..].parse());
                self.ahead = counts.next().and_then(Result::ok).unwrap_or(0);
                self.behind = counts.next().and_then(Result::ok).unwrap_or(0);
            }
            _ => {}
        }
    }
}

fn counts(git: &Git, born: bool) -> HashMap<String, (u32, u32)> {
    let base = if born { "HEAD" } else { NOTHING };
    let words = ["diff", "--numstat", "-z", "--relative", "--no-renames"];
    let safely = [
        "--no-ext-diff",
        "--no-textconv",
        "--ignore-submodules=dirty",
    ];
    let words = [&words[..], &safely, &[base, "--", "."]].concat();
    let told = git.run(&words).unwrap_or_default();
    let told = String::from_utf8_lossy(&told);
    let lines = told.split('\0').filter_map(|line| {
        let mut parts = line.splitn(3, '\t');
        let (added, removed) = (parts.next()?, parts.next()?);
        let count = |text: &str| text.parse().unwrap_or(0);
        Some((parts.next()?.to_owned(), (count(added), count(removed))))
    });
    lines.collect()
}

fn lines_of(path: &Path) -> u32 {
    let mut bytes = Vec::new();
    let small = path.symlink_metadata();
    if small.is_ok_and(|about| about.is_file() && about.len() <= LONGEST_COUNTED)
        && let Ok(mut file) = File::open(path)
        && file.read_to_end(&mut bytes).is_ok()
        && !bytes.contains(&0)
    {
        let ends = bytes.iter().filter(|byte| **byte == b'\n').count();
        let unfinished = bytes.last().is_some_and(|last| *last != b'\n');
        return u32::try_from(ends + usize::from(unfinished)).unwrap_or(u32::MAX);
    }
    0
}

pub fn remote_name(git: &Git, branch: Option<&str>) -> Option<String> {
    let set = branch.map(|branch| format!("branch.{branch}.remote"));
    let set = set.and_then(|name| git.text(&["config", "--get", &name]).ok());
    if let Some(set) = set.filter(|set| !set.is_empty() && set != ".") {
        return Some(set);
    }
    let names = git.text(&["remote"]).ok()?;
    let has_origin = names.lines().any(|name| name == "origin");
    let name = if has_origin {
        Some("origin")
    } else {
        names.lines().next()
    };
    name.map(str::to_owned)
}

pub fn remote_page(git: &Git, name: &str) -> Option<Remote> {
    Remote::read(&git.text(&["remote", "get-url", "--", name]).ok()?)
}

pub fn main_branch(git: &Git, remote: &str, branches: &[String]) -> Option<String> {
    let place = format!("refs/remotes/{remote}/HEAD");
    let known = git.text(&["symbolic-ref", "--short", &place]).ok();
    let known = known.and_then(|name| name.strip_prefix(&format!("{remote}/")).map(str::to_owned));
    known.or_else(|| {
        let usual = ["main", "master"].into_iter();
        let mut usual = usual.filter(|name| branches.iter().any(|branch| branch == name));
        usual.next().map(str::to_owned)
    })
}

pub fn read(folder: &Path) -> Result<Option<GitState>, String> {
    let Some(repository) = branches::read(folder) else {
        return Ok(None);
    };
    let git = Git::that_only_looks(folder);
    let status = status(&git)?;
    let counts = counts(&git, status.born);
    let more = status.files.len().saturating_sub(MOST_FILES);
    let files = status.files.iter().take(MOST_FILES).map(|file| {
        let known = counts.get(&file.path).copied();
        let (added, removed) = known.unwrap_or_else(|| (lines_of(&folder.join(&file.path)), 0));
        GitFile {
            path: file.path.clone(),
            change: file.change,
            added,
            removed,
        }
    });
    let files = files.collect();
    let remote = remote_name(&git, repository.branch.as_deref());
    let place = |remote: &String| Some(format!("{remote}/{}", repository.branch.as_ref()?));
    let same = status.upstream.is_some() && status.upstream == remote.as_ref().and_then(place);
    let to_push = match &remote {
        Some(_) if same => status.ahead,
        Some(remote) if status.born => not_on(&git, remote),
        _ => 0,
    };
    let cant_push = match (&repository.branch, &remote) {
        (_, None) => Some("This repository has no remote to push to."),
        (None, _) => Some("No branch is open. Make one first."),
        _ if !status.born => Some("There is nothing to push yet."),
        _ if same && to_push == 0 => Some("Everything is pushed."),
        _ => None,
    };
    let cant_open = match (&repository.branch, &remote) {
        (_, None) => Some("This repository has no remote."),
        (None, _) => Some("No branch is open. Make one first."),
        (Some(branch), Some(remote)) => {
            let main = main_branch(&git, remote, &repository.branches);
            if remote_page(&git, remote).is_none() {
                Some("This works only with GitHub, GitLab, Bitbucket and Codeberg.")
            } else if main.as_ref() == Some(branch) {
                Some("Make a new branch first, then commit there.")
            } else if !status.born {
                Some("Commit something first.")
            } else {
                None
            }
        }
    };
    Ok(Some(GitState {
        branch: repository.branch,
        branches: repository.branches,
        files,
        more_files: u32::try_from(more).unwrap_or(u32::MAX),
        to_push,
        to_pull: status.behind,
        cant_push: cant_push.map(str::to_owned),
        cant_open_pull_request: cant_open.map(str::to_owned),
    }))
}

fn not_on(git: &Git, remote: &str) -> u32 {
    let theirs = format!("--remotes={remote}");
    let count = git.text(&["rev-list", "--count", "HEAD", "--not", &theirs]);
    count.ok().and_then(|count| count.parse().ok()).unwrap_or(0)
}
