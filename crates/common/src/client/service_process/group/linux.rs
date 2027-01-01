use std::fs;
use std::io;
use std::process::{Child, Command};

use rustix::process::{Pid, Signal, getpid, kill_process, setsid};

const AFTER_THE_NAME: char = ')';
const SESSION: usize = 3;
const MOST_ROUNDS: usize = 8;

pub struct Group {
    session: Option<Pid>,
}

fn session_in(stat: &str) -> Option<i32> {
    let (_, known) = stat.rsplit_once(AFTER_THE_NAME)?;
    known.split_whitespace().nth(SESSION)?.parse().ok()
}

fn members(session: Pid) -> Vec<Pid> {
    let Ok(running) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    let ids = running.flatten().filter_map(|process| {
        let id: i32 = process.file_name().to_str()?.parse().ok()?;
        let stat = fs::read_to_string(process.path().join("stat")).ok()?;
        let is_member = session_in(&stat) == Some(session.as_raw_nonzero().get());
        Pid::from_raw(id).filter(|_| is_member && !is_dead(&stat))
    });
    ids.filter(|id| *id != getpid()).collect()
}

fn is_dead(stat: &str) -> bool {
    let known = stat.rsplit_once(AFTER_THE_NAME);
    known.is_some_and(|(_, known)| known.trim_start().starts_with(['Z', 'X']))
}

fn end_all_in(session: Pid) {
    for _ in 0..MOST_ROUNDS {
        let members = members(session);
        if members.is_empty() {
            return;
        }
        for member in members {
            let _ = kill_process(member, Signal::KILL);
        }
    }
}

impl Group {
    pub fn new() -> io::Result<Self> {
        Ok(Self { session: None })
    }

    pub fn add(&mut self, child: &Child) -> io::Result<()> {
        let before = self.session.replace(Pid::from_child(child));
        before.into_iter().for_each(end_all_in);
        Ok(())
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.session.take().into_iter().for_each(end_all_in);
    }
}

pub fn stay_unseen(_: &mut Command) {}

pub fn lead() -> Option<Group> {
    let session = Some(setsid().ok()?);
    Some(Group { session })
}

#[cfg(test)]
pub mod examples {
    use std::io;
    use std::process::{Command, Stdio};

    pub fn until_input_ends() -> io::Result<Command> {
        let mut command = Command::new("cat");
        command.stdout(Stdio::null());
        Ok(command)
    }

    pub fn give_up_at_once() -> io::Result<Command> {
        Ok(Command::new("false"))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn the_session_is_found_behind_any_name() {
        let stat = "17 (a) b) c) S 1 17 12 0 -1 4194560";
        assert_eq!(session_in(stat), Some(12));
        assert_eq!(session_in("17 (sh) S 1"), None);
        assert!(is_dead("17 (sh) Z 1 17 12") && !is_dead(stat));
    }

    #[test]
    fn nothing_outlives_the_group() {
        let mut group = Group::new().unwrap();
        let mut child = Command::new("setsid")
            .args(["sh", "-c", "(sleep 60; echo late) & echo go; sleep 60"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        group.add(&child).unwrap();
        let mut heard = child.stdout.take().unwrap();
        heard.read_exact(&mut [0; 3]).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        let start = Instant::now();
        drop(group);
        let mut rest = String::new();
        heard.read_to_string(&mut rest).unwrap();
        child.wait().unwrap();
        assert!(rest.is_empty() && start.elapsed() < Duration::from_secs(10));
    }
}
