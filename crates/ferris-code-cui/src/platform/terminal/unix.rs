use std::fs::File;
use std::io::{self, IsTerminal};
use std::mem::{MaybeUninit, transmute};
use std::os::fd::{AsFd, AsRawFd};
use std::ptr;
use std::thread;
use std::time::Duration;

use appcui::backend::Type;
use appcui::graphics::Size;
use libc::{SIG_BLOCK, SIG_DFL, SIG_IGN, SIGWINCH, STDOUT_FILENO, c_int, sigset_t};

const TRIES: usize = 3;
const LATER: Duration = Duration::from_millis(80);
const UNTIL_IT_HEARS: Duration = Duration::from_micros(200);

pub fn backend() -> Type {
    Type::Termios
}

pub fn watch_its_size(wake: impl Fn() + Send + 'static) {
    if !io::stdout().is_terminal() {
        return;
    }
    let signals = only_changes_of_size();
    if unsafe { libc::pthread_sigmask(SIG_BLOCK, &signals, ptr::null_mut()) } != 0 {
        return;
    }
    thread::spawn(move || {
        let mut signal = 0;
        while unsafe { libc::sigwait(&signals, &mut signal) } == 0 {
            for _ in 0..TRIES {
                wake();
                thread::sleep(LATER);
            }
        }
    });
}

pub fn keep_its_size(seen: Size) {
    if real_size().is_some_and(|real| real != seen) {
        tell_the_library();
        thread::sleep(UNTIL_IT_HEARS);
        let _ = without_a_terminal(tell_the_library);
    }
}

fn real_size() -> Option<Size> {
    let mut size = MaybeUninit::<libc::winsize>::uninit();
    let size = unsafe {
        if libc::ioctl(STDOUT_FILENO, libc::TIOCGWINSZ, size.as_mut_ptr()) == -1 {
            return None;
        }
        size.assume_init()
    };
    let size = Size::new(size.ws_col.into(), size.ws_row.into());
    (size.width > 0 && size.height > 0).then_some(size)
}

fn only_changes_of_size() -> sigset_t {
    let mut signals = MaybeUninit::uninit();
    unsafe {
        libc::sigemptyset(signals.as_mut_ptr());
        libc::sigaddset(signals.as_mut_ptr(), SIGWINCH);
        signals.assume_init()
    }
}

fn tell_the_library() {
    let mut action = MaybeUninit::<libc::sigaction>::uninit();
    unsafe {
        if libc::sigaction(SIGWINCH, ptr::null(), action.as_mut_ptr()) != 0 {
            return;
        }
        let action = action.assume_init();
        let handler = action.sa_sigaction;
        let is_simple = action.sa_flags & libc::SA_SIGINFO == 0;
        if is_simple && handler != SIG_DFL && handler != SIG_IGN {
            transmute::<usize, extern "C" fn(c_int)>(handler)(SIGWINCH);
        }
    }
}

fn without_a_terminal(act: fn()) -> io::Result<()> {
    let nothing = File::open("/dev/null")?;
    let terminal = io::stdout().as_fd().try_clone_to_owned()?;
    unsafe {
        if libc::dup2(nothing.as_raw_fd(), STDOUT_FILENO) == -1 {
            return Err(io::Error::last_os_error());
        }
        act();
        libc::dup2(terminal.as_raw_fd(), STDOUT_FILENO);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    static ASKED: AtomicBool = AtomicBool::new(false);

    fn asks() {
        ASKED.store(io::stdout().is_terminal(), Ordering::Release);
    }

    #[test]
    fn the_terminal_is_away_only_for_a_moment() {
        let before = io::stdout().is_terminal();
        ASKED.store(true, Ordering::Release);
        without_a_terminal(asks).unwrap();
        assert!(!ASKED.load(Ordering::Acquire));
        assert_eq!(io::stdout().is_terminal(), before);
    }
}
