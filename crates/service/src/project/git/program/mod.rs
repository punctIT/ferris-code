mod filters;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;

use sandbox::set_apart;

const LONGEST_WORDS: usize = 600;

const ONLY_LOOKS: [&str; 6] = [
    "--no-optional-locks",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.hooksPath=/dev/null",
    "--no-pager",
];
const FETCHES_NOTHING: [(&str, &str); 2] =
    [("GIT_ALLOW_PROTOCOL", "none"), ("GIT_NO_LAZY_FETCH", "1")];

pub struct Git {
    folder: PathBuf,
    before: Vec<String>,
    only_looks: bool,
}

impl Git {
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            before: Vec::new(),
            only_looks: false,
        }
    }

    pub fn that_only_looks(folder: &Path) -> Self {
        let mut git = Self {
            before: ONLY_LOOKS.map(str::to_owned).into(),
            only_looks: true,
            ..Self::in_folder(folder)
        };
        let filters = filters::defined_in(&git);
        git.before.extend(filters::switched_off(&filters));
        git
    }

    fn command(&self, words: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .current_dir(&self.folder)
            .args(["--literal-pathspecs", "-c", "color.ui=false"])
            .args(&self.before)
            .args(words)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_EDITOR", "true")
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if self.only_looks {
            command.envs(FETCHES_NOTHING);
        }
        set_apart(&mut command);
        command
    }

    pub fn run(&self, words: &[&str]) -> Result<Vec<u8>, String> {
        finished(self.command(words).output())
    }

    pub fn text(&self, words: &[&str]) -> Result<String, String> {
        let output = self.run(words)?;
        Ok(String::from_utf8_lossy(&output).trim().to_owned())
    }

    pub fn run_with(&self, words: &[&str], input: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut child = self
            .command(words)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|err| cant_start(&err))?;
        let writing = child
            .stdin
            .take()
            .map(|mut to| thread::spawn(move || to.write_all(&input)));
        let output = child.wait_with_output();
        if let Some(writing) = writing {
            let _ = writing.join();
        }
        finished(output)
    }
}

fn cant_start(err: &io::Error) -> String {
    if err.kind() == io::ErrorKind::NotFound {
        "Git isn't installed on this computer.".into()
    } else {
        format!("Git can't start: {err}")
    }
}

fn finished(output: io::Result<Output>) -> Result<Vec<u8>, String> {
    let output = output.map_err(|err| cant_start(&err))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let told = [output.stderr, output.stdout];
    let told = told.iter().map(|part| String::from_utf8_lossy(part));
    let told = told.map(|part| part.trim().to_owned());
    let words = told.into_iter().find(|part| !part.is_empty());
    Err(words.map_or_else(
        || "Git failed without saying why.".into(),
        |words| plain(&words),
    ))
}

fn plain(words: &str) -> String {
    let known = [
        (
            "Please tell me who you are",
            "Git doesn't know who you are yet. Set your name and email with git config, then try again.",
        ),
        (
            "[rejected]",
            "The remote has commits you don't have yet. Bring them in, then push again.",
        ),
        (
            "would be overwritten by checkout",
            "Some uncommitted changes would be lost. Commit them first.",
        ),
        ("Authentication failed", "The remote refused your sign-in."),
        (
            "could not read Username",
            "Git isn't signed in to the remote. Sign in with git once, then try again.",
        ),
        (
            "Could not resolve host",
            "The remote can't be reached. Check your internet connection.",
        ),
        (
            "index.lock",
            "Another git program is at work in this folder. Try again in a moment.",
        ),
        (
            "dubious ownership",
            "This folder belongs to another user, so git refuses to work in it.",
        ),
    ];
    if let Some((_, better)) = known.iter().find(|(sign, _)| words.contains(sign)) {
        return (*better).to_owned();
    }
    let lines = words.lines().filter(|line| !line.starts_with("hint:"));
    let lines = lines.map(|line| {
        let line = line.trim_end();
        let line = line.strip_prefix("fatal: ").unwrap_or(line);
        line.strip_prefix("error: ").unwrap_or(line)
    });
    let all = lines.collect::<Vec<_>>().join("\n");
    match all.char_indices().nth(LONGEST_WORDS) {
        Some((end, _)) => format!("{}…", &all[..end]),
        None => all,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_git_says_is_kept_short_and_plain() {
        let words = "error: failed\nhint: do this\nfatal: really";
        assert_eq!(plain(words), "failed\nreally");
        assert!(plain(" ! [rejected] main -> main (fetch first)").starts_with("The remote has"));
        assert_eq!(plain(&"x".repeat(900)).chars().count(), LONGEST_WORDS + 1);
    }
}
