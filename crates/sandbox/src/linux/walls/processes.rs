use std::io;

use rustix::process::{Resource, Rlimit, setrlimit};

const ENDED_BY_A_SIGNAL: i32 = 128;
const FIRST_OF_THE_OTHERS: u32 = 3;
const MOST_AT_ONCE: u64 = 4096;

pub fn go_on_in_a_child() -> io::Result<()> {
    match unsafe { libc::fork() } {
        -1 => Err(io::Error::last_os_error()),
        0 => {
            let ends_with_it = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) };
            if ends_with_it == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        }
        child => stand_by(child),
    }
}

pub fn limit_how_many() -> io::Result<()> {
    let most = Some(MOST_AT_ONCE);
    let limit = Rlimit {
        current: most,
        maximum: most,
    };
    Ok(setrlimit(Resource::Nproc, limit)?)
}

pub fn pass_on_nothing_open() -> io::Result<()> {
    let when_it_starts = libc::CLOSE_RANGE_CLOEXEC;
    let (first, last) = (FIRST_OF_THE_OTHERS, u32::MAX);
    let done = unsafe { libc::syscall(libc::SYS_close_range, first, last, when_it_starts) };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

pub fn hide_what_it_knows() -> io::Result<()> {
    let is_hidden = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) };
    if is_hidden == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn stand_by(child: libc::pid_t) -> ! {
    unsafe {
        libc::syscall(libc::SYS_close_range, FIRST_OF_THE_OTHERS, u32::MAX, 0);
    }
    loop {
        let mut status = 0;
        let ended = unsafe { libc::waitpid(-1, &raw mut status, 0) };
        let was_disturbed = ended == -1 && unsafe { *libc::__errno_location() } == libc::EINTR;
        if ended == child {
            let code = if libc::WIFSIGNALED(status) {
                ENDED_BY_A_SIGNAL + libc::WTERMSIG(status)
            } else {
                libc::WEXITSTATUS(status)
            };
            unsafe { libc::_exit(code) };
        }
        if ended == -1 && !was_disturbed {
            unsafe { libc::_exit(1) };
        }
    }
}
