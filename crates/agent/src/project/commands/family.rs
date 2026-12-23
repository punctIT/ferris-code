use std::io;

#[cfg(windows)]
pub struct Family {
    _job: win32job::Job,
}

#[cfg(windows)]
impl Family {
    pub fn of(child: &impl std::os::windows::io::AsRawHandle) -> io::Result<Self> {
        let mut limits = win32job::ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = win32job::Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        job.assign_process(child.as_raw_handle() as isize)
            .map_err(io::Error::other)?;
        Ok(Self { _job: job })
    }
}

#[cfg(unix)]
pub struct Family {
    leader: rustix::process::Pid,
}

#[cfg(unix)]
impl Family {
    pub fn of(child: &std::process::Child) -> io::Result<Self> {
        let leader = rustix::process::Pid::from_child(child);
        Ok(Self { leader })
    }
}

#[cfg(unix)]
impl Drop for Family {
    fn drop(&mut self) {
        use rustix::process::{Signal, kill_process_group};

        let _ = kill_process_group(self.leader, Signal::KILL);
    }
}
