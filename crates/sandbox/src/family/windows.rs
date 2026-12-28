use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Command, ExitStatus};

const NO_WINDOW: u32 = 0x0800_0000;

pub struct Family {
    job: win32job::Job,
}

impl Family {
    pub fn of(child: &impl AsRawHandle) -> io::Result<Self> {
        let mut limits = win32job::ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = win32job::Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        job.assign_process(child.as_raw_handle() as isize)
            .map_err(io::Error::other)?;
        Ok(Self { job })
    }

    pub(crate) fn job(&self) -> &win32job::Job {
        &self.job
    }
}

pub fn set_apart(command: &mut Command) {
    command.creation_flags(NO_WINDOW);
}

pub fn code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}
