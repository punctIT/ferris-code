use std::fs::{self, File};
use std::io;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use common::connection::pipe;
use common::data;

pub const ROLE: &str = "--service";

const TIME_TO_LEAVE: Duration = Duration::from_millis(1500);
const PATIENCE: [Duration; 5] = [
    Duration::ZERO,
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(5),
    Duration::from_secs(15),
];
const STEADY: Duration = Duration::from_secs(60);

type Recipe = Box<dyn Fn() -> io::Result<Command> + Send>;

#[derive(Clone)]
pub struct ServiceProcess(Arc<Mutex<State>>);

struct State {
    recipe: Recipe,
    child: Option<Child>,
    group: Option<Group>,
    started: Option<Instant>,
    failures: usize,
    stopped: bool,
}

impl ServiceProcess {
    pub fn of_this_app() -> Option<Self> {
        pipe::is_usual().then(|| Self::new(Box::new(this_program)))
    }

    fn new(recipe: Recipe) -> Self {
        Self(Arc::new(Mutex::new(State {
            recipe,
            child: None,
            group: None,
            started: None,
            failures: 0,
            stopped: false,
        })))
    }

    pub fn keep_running(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(err) = state.keep_running() {
            eprintln!("ferris-code: can't start the service: {err}");
        }
    }

    pub fn stop(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.stop();
    }

    #[cfg(test)]
    fn id(&self) -> Option<u32> {
        self.0.lock().unwrap().child.as_ref().map(Child::id)
    }
}

impl State {
    fn keep_running(&mut self) -> io::Result<()> {
        if self.stopped {
            return Ok(());
        }
        if let Some(child) = &mut self.child
            && child.try_wait()?.is_none()
        {
            return Ok(());
        }
        let ran = self.started.map(|at| at.elapsed());
        if ran.is_some_and(|ran| ran > STEADY) {
            self.failures = 0;
        }
        let patience = PATIENCE[self.failures.min(PATIENCE.len() - 1)];
        if ran.is_some_and(|ran| ran < patience) {
            return Ok(());
        }
        self.failures += 1;
        self.started = Some(Instant::now());
        if self.group.is_none() {
            self.group = Some(Group::new()?);
        }
        let mut child = (self.recipe)()?.stdin(Stdio::piped()).spawn()?;
        if let Some(group) = &self.group
            && let Err(err) = group.add(&child)
        {
            let _ = child.kill();
            return Err(err);
        }
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) {
        self.stopped = true;
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            let asked = Instant::now();
            while matches!(child.try_wait(), Ok(None)) {
                if asked.elapsed() > TIME_TO_LEAVE {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        self.group = None;
    }
}

fn this_program() -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg(ROLE).stdout(log()).stderr(Stdio::null());
    Ok(command)
}

fn log() -> Stdio {
    let file = data::folder().and_then(|folder| {
        fs::create_dir_all(&folder).ok()?;
        File::create(folder.join("service.log")).ok()
    });
    file.map_or_else(Stdio::null, Stdio::from)
}

#[cfg(windows)]
struct Group(win32job::Job);

#[cfg(windows)]
impl Group {
    fn new() -> io::Result<Self> {
        let mut limits = win32job::ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = win32job::Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        Ok(Self(job))
    }

    fn add(&self, child: &Child) -> io::Result<()> {
        use std::os::windows::io::AsRawHandle;
        let handle = child.as_raw_handle() as isize;
        self.0.assign_process(handle).map_err(io::Error::other)
    }
}

#[cfg(not(windows))]
struct Group;

#[cfg(not(windows))]
impl Group {
    fn new() -> io::Result<Self> {
        Ok(Self)
    }

    fn add(&self, _: &Child) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    fn unseen(program: &str) -> Command {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

        let mut command = Command::new(program);
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }

    #[cfg(not(windows))]
    fn unseen(program: &str) -> Command {
        Command::new(program)
    }

    fn until_input_ends() -> io::Result<Command> {
        let mut command = unseen(if cfg!(windows) { "findstr" } else { "cat" });
        if cfg!(windows) {
            command.arg("x");
        }
        command.stdout(Stdio::null());
        Ok(command)
    }

    fn give_up_at_once() -> io::Result<Command> {
        let mut command = unseen(if cfg!(windows) { "findstr" } else { "false" });
        command.stdout(Stdio::null()).stderr(Stdio::null());
        Ok(command)
    }

    fn wait_for_the_end(service: &ServiceProcess) {
        let start = Instant::now();
        loop {
            let mut state = service.0.lock().unwrap();
            if state.child.as_mut().unwrap().try_wait().unwrap().is_some() {
                return;
            }
            drop(state);
            assert!(start.elapsed() < Duration::from_secs(10));
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn it_leaves_by_itself_when_the_app_closes() {
        let service = ServiceProcess::new(Box::new(until_input_ends));
        service.keep_running();
        let first = service.id();
        assert!(first.is_some());
        service.keep_running();
        assert_eq!(service.id(), first);
        let asked = Instant::now();
        service.stop();
        assert!(asked.elapsed() < TIME_TO_LEAVE);
        service.keep_running();
        assert_eq!(service.id(), None);
    }

    #[test]
    fn it_comes_back_after_a_crash() {
        let service = ServiceProcess::new(Box::new(until_input_ends));
        service.keep_running();
        let first = service.id();
        let mut state = service.0.lock().unwrap();
        state.child.as_mut().unwrap().kill().unwrap();
        state.started = Some(Instant::now() - Duration::from_secs(2));
        drop(state);
        wait_for_the_end(&service);
        service.keep_running();
        assert_ne!(service.id(), first);
        service.stop();
    }

    #[test]
    fn it_is_not_started_over_and_over() {
        let service = ServiceProcess::new(Box::new(give_up_at_once));
        service.keep_running();
        let first = service.id();
        wait_for_the_end(&service);
        service.0.lock().unwrap().started = Some(Instant::now());
        for _ in 0..5 {
            service.keep_running();
        }
        assert_eq!(service.id(), first);
        service.stop();
    }

    #[cfg(windows)]
    #[test]
    fn nothing_outlives_the_group() {
        use std::io::{Read, Write};

        let group = Group::new().unwrap();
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
