mod programs;
mod steps;

use crate::SYSTEM;
use crate::reach::Reach;
use programs::{ALWAYS_ONLINE, GIT, ONLINE_WITH, SHARE_NAMES, WRITE_FOR_GIT};
use steps::{name, steps};

const HERE: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];
const BEFORE_A_PROGRAM: [&str; 6] = ["&", ".", "env", "exec", "nohup", "time"];
const PYTHONS: [&str; 3] = ["py", "python", "python3"];
const SERVER: &str = "uvicorn";
const SPLITS_IN_MORE: [&str; 2] = ["--reload", "--workers"];

pub struct System {
    pub never_inside: &'static [&'static str],
    pub online_only_outside: &'static [&'static str],
    pub servers_may_split: bool,
    pub shares_localhost: bool,
    pub shares_names: fn() -> bool,
}

pub fn shares_localhost() -> bool {
    SYSTEM.shares_localhost
}

pub fn at_least(command: &str) -> Reach {
    let steps = steps(command);
    let reaches = steps.iter().map(|words| of_step(words));
    reaches.max().unwrap_or(Reach::Project)
}

fn of_step(words: &[String]) -> Reach {
    let is_before = |word: &&String| {
        BEFORE_A_PROGRAM.contains(&word.as_str())
            || (word.contains('=') && !word.contains(['/', '\\']))
    };
    let mut words: Vec<&String> = words.iter().skip_while(is_before).collect();
    let is_module =
        words.len() > 2 && words[1] == "-m" && PYTHONS.contains(&name(words[0]).as_str());
    if is_module {
        words.drain(..2);
    }
    let Some(program) = words.first().map(|word| name(word)) else {
        return Reach::Project;
    };
    let is_in = |list: &[&str]| list.contains(&program.as_str());
    let splits = |word: &&String| SPLITS_IN_MORE.iter().any(|way| word.starts_with(way));
    if is_in(SYSTEM.never_inside)
        || (program == GIT && does(&words, WRITE_FOR_GIT))
        || (is_in(SHARE_NAMES) && !(SYSTEM.shares_names)())
        || (program == SERVER && !SYSTEM.servers_may_split && words.iter().any(splits))
    {
        return Reach::Everything;
    }
    let mut online = ONLINE_WITH.iter();
    let goes_online = is_in(ALWAYS_ONLINE)
        || online.any(|(programs, verbs)| is_in(programs) && does(&words, verbs));
    let is_nearby = words
        .iter()
        .any(|word| HERE.iter().any(|here| word.contains(here)));
    match goes_online {
        true if is_nearby && SYSTEM.shares_localhost => Reach::Project,
        true if is_in(SYSTEM.online_only_outside) && !is_nearby => Reach::Everything,
        true => Reach::Online,
        false => Reach::Project,
    }
}

fn does(words: &[&String], verbs: &[&str]) -> bool {
    let is_elsewhere = words.iter().any(|word| *word == "-C" || *word == "-c");
    let said = words
        .iter()
        .skip(1)
        .filter(|word| !word.starts_with(['-', '+']));
    let mut said = said.take(if is_elsewhere { 2 } else { 1 });
    said.any(|word| verbs.contains(&word.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_reaches_for_the_internet_is_known_by_name() {
        for command in [
            "pip install requests",
            "python -m pip install -r requirements.txt",
            "cd app && git clone https://example.com/a.git",
            "go mod tidy",
            "FOO=1 pip3 download x",
        ] {
            assert_eq!(at_least(command), Reach::Online, "{command}");
        }
        for command in ["curl https://example.com", "cargo add serde"] {
            assert!(at_least(command) > Reach::Project, "{command}");
        }
        let nearby = if SYSTEM.shares_localhost {
            Reach::Project
        } else {
            Reach::Online
        };
        assert_eq!(at_least("curl http://localhost:3000/a"), nearby);
    }

    #[test]
    fn what_never_works_inside_is_known_by_name() {
        for command in [
            "docker compose up -d mongodb",
            "cd app && docker compose ps 2>&1",
            "git commit -m 'more'",
            "git -C app add .",
        ] {
            assert_eq!(at_least(command), Reach::Everything, "{command}");
        }
    }

    #[test]
    fn others_are_tried_inside_first() {
        for command in [
            "",
            "cargo test",
            "python -m uvicorn app:app --port 8000",
            "echo \"a; docker ps\"",
            "cat docker.txt",
            "git log -3",
            "git status",
            "node server.js",
            "npm-check",
        ] {
            assert_eq!(at_least(command), Reach::Project, "{command}");
        }
    }
}
