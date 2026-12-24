use std::path::Path;

use common::{GitChange, GitDone, GitWork};

use crate::project::git::branches;
use crate::project::git::program::Git;
use crate::project::git::status::{main_branch, remote_name, remote_page, status};

const FROM_INPUT: [&str; 2] = ["--pathspec-from-file=-", "--pathspec-file-nul"];
const SEND: [&str; 3] = ["push", "--set-upstream", "--"];

pub fn work(folder: &Path, work: &GitWork) -> Result<GitDone, String> {
    let git = Git::in_folder(folder);
    match work {
        GitWork::Commit { message, paths } => commit(&git, message, paths),
        GitWork::StartBranch(name) => start_branch(&git, name),
        GitWork::SwitchTo(name) => switch(&git, folder, name),
        GitWork::Push => push(&git, folder),
        GitWork::OpenPullRequest => open_pull_request(&git, folder),
    }
}

fn commit(git: &Git, message: &str, paths: &[String]) -> Result<GitDone, String> {
    let message = message.trim();
    if message.is_empty() {
        return Err("Write what changed first.".into());
    }
    let status = status(git)?;
    if status.files.iter().any(|f| f.change == GitChange::Conflict) {
        return Err("Some files are in conflict. Settle them first.".into());
    }
    let chosen = status
        .files
        .iter()
        .filter(|file| paths.contains(&file.path));
    let chosen: Vec<_> = chosen.collect();
    if chosen.is_empty() {
        return Err("There is nothing to commit.".into());
    }
    let list = |only_new: bool| -> Vec<u8> {
        let files = chosen.iter().filter(|file| !(only_new && file.tracked));
        files
            .flat_map(|file| [file.path.as_bytes(), b"\0"].concat())
            .collect()
    };
    let new = list(true);
    if !new.is_empty() {
        git.run_with(&[&["add"], &FROM_INPUT[..]].concat(), new)?;
    }
    let merging = git.text(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"]);
    if merging.is_ok() {
        let tracked = [&["add", "-u"], &FROM_INPUT[..]].concat();
        git.run_with(&tracked, list(false))?;
        git.run(&["commit", "-m", message])?;
    } else {
        let only = [&["commit", "-m", message, "--only"], &FROM_INPUT[..]].concat();
        git.run_with(&only, list(false))?;
    }
    let id = git.text(&["rev-parse", "--short", "HEAD"])?;
    Ok(GitDone::Told(match chosen.len() {
        1 => format!("Committed 1 file as {id}."),
        files => format!("Committed {files} files as {id}."),
    }))
}

fn start_branch(git: &Git, name: &str) -> Result<GitDone, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join("-");
    if name.is_empty() {
        return Err("Write a name for the branch.".into());
    }
    if git.run(&["check-ref-format", "--branch", &name]).is_err() {
        return Err("Git can't use this name for a branch.".into());
    }
    git.run(&["switch", "--create", &name])?;
    Ok(GitDone::Told(format!("Now on the new branch {name}.")))
}

fn switch(git: &Git, folder: &Path, name: &str) -> Result<GitDone, String> {
    let known = branches::read(folder).map(|found| found.branches);
    if !known.is_some_and(|known| known.iter().any(|branch| branch == name)) {
        return Err("This branch no longer exists.".into());
    }
    git.run(&["switch", "--no-guess", name])?;
    Ok(GitDone::Told(format!("Now on {name}.")))
}

fn branch_and_remote(git: &Git, folder: &Path) -> Result<(String, String), String> {
    let branch = branches::read(folder).and_then(|found| found.branch);
    let branch = branch.ok_or("No branch is open. Make one first.")?;
    let remote =
        remote_name(git, Some(&branch)).ok_or("This repository has no remote to push to.")?;
    Ok((branch, remote))
}

fn push(git: &Git, folder: &Path) -> Result<GitDone, String> {
    let (branch, remote) = branch_and_remote(git, folder)?;
    git.run(&[&SEND[..], &[&remote, "HEAD"]].concat())?;
    Ok(GitDone::Told(format!("Pushed {branch} to {remote}.")))
}

fn open_pull_request(git: &Git, folder: &Path) -> Result<GitDone, String> {
    let (branch, remote) = branch_and_remote(git, folder)?;
    let known = branches::read(folder).map(|found| found.branches);
    let main = main_branch(git, &remote, &known.unwrap_or_default());
    let main = main.unwrap_or_else(|| "main".into());
    if main == branch {
        return Err("Make a new branch first, then commit there.".into());
    }
    let page = remote_page(git, &remote).and_then(|page| page.new_pull_request(&branch, &main));
    let page = page.ok_or("This works only with GitHub, GitLab, Bitbucket and Codeberg.")?;
    git.run(&[&SEND[..], &[&remote, "HEAD"]].concat())?;
    Ok(GitDone::OpenPage(page))
}
