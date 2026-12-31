use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

pub struct Group(win32job::Job);

impl Group {
    pub fn new() -> io::Result<Self> {
        let mut limits = win32job::ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = win32job::Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        Ok(Self(job))
    }

    pub fn add(&mut self, child: &Child) -> io::Result<()> {
        let handle = child.as_raw_handle() as isize;
        self.0.assign_process(handle).map_err(io::Error::other)
    }
}

pub fn stay_unseen(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}

pub fn lead() -> Option<Group> {
    None
}

#[cfg(test)]
pub mod examples {
    use std::io;
    use std::process::{Command, Stdio};

    use super::stay_unseen;

    pub fn unseen(program: &str) -> Command {
        let mut command = Command::new(program);
        stay_unseen(&mut command);
        command
    }

    pub fn until_input_ends() -> io::Result<Command> {
        let mut command = unseen("findstr");
        command.arg("x").stdout(Stdio::null());
        Ok(command)
    }

    pub fn give_up_at_once() -> io::Result<Command> {
        let mut command = unseen("findstr");
        command.stdout(Stdio::null()).stderr(Stdio::null());
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    use super::Group;
    use super::examples::unseen;

    #[test]
    fn nothing_outlives_the_group() {
        let mut group = Group::new().unwrap();
        let mut child = unseen("cmd")
            .args(["/D", "/C", "set /p go= & ping -n 60 127.0.0.1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        group.add(&child).unwrap();
        child.stdin.take().unwrap().write_all(b"go\r\n").unwrap();
        let mut heard_from_ping = child.stdout.take().unwrap();
        heard_from_ping.read_exact(&mut [0; 16]).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        let start = Instant::now();
        drop(group);
        heard_from_ping.read_to_end(&mut Vec::new()).unwrap();
        child.wait().unwrap();
        assert!(start.elapsed() < Duration::from_secs(10));
    }
}
