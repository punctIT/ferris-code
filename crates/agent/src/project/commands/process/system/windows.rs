use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};
use std::{env, io};

const NO_WINDOW: u32 = 0x0800_0000;

const BEFORE: &str = "\
$ProgressPreference = 'SilentlyContinue'
$OutputEncoding = [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
";
const AFTER: &str = "
if ($?) { exit 0 } elseif ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE } else { exit 1 }";

pub struct Family {
    _job: win32job::Job,
}

impl Family {
    pub fn of(child: &impl AsRawHandle) -> io::Result<Self> {
        let mut limits = win32job::ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = win32job::Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        job.assign_process(child.as_raw_handle() as isize)
            .map_err(io::Error::other)?;
        Ok(Self { _job: job })
    }
}

pub fn set_apart(command: &mut Command) {
    command.creation_flags(NO_WINDOW);
}

pub fn shell(text: &str) -> Command {
    let windows = env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);
    let mut shell = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    shell
        .args(["-NoLogo", "-NoProfile", "-NonInteractive"])
        .args(["-ExecutionPolicy", "RemoteSigned", "-Command"])
        .arg(format!("{BEFORE}{text}{AFTER}"));
    shell
}

pub fn about_shell() -> &'static str {
    "with Windows PowerShell 5.1; separate commands with ; because && doesn't exist there"
}

pub fn code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}
