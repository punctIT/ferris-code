use std::path::Path;
use std::process::Command;

const SETTINGS: [(&str, &str); 7] = [
    ("GIT_PAGER", "cat"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("NO_COLOR", "1"),
    ("PAGER", "cat"),
    ("PYTHONIOENCODING", "utf-8"),
    ("PYTHONUNBUFFERED", "1"),
    ("TERM", "dumb"),
];

pub fn command(text: &str, folder: &Path) -> Command {
    let mut command = shell(text);
    command.current_dir(folder).envs(SETTINGS);
    command
}

pub fn quietly(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.envs(SETTINGS);
    alone(&mut command);
    command
}

#[cfg(windows)]
fn alone(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(NO_WINDOW);
}

#[cfg(unix)]
fn alone(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

#[cfg(windows)]
fn shell(text: &str) -> Command {
    use std::path::PathBuf;

    const BEFORE: &str = "\
$ProgressPreference = 'SilentlyContinue'
$OutputEncoding = [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
";
    const AFTER: &str = "
if ($?) { exit 0 } elseif ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE } else { exit 1 }";

    let windows =
        std::env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);
    let mut shell = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    shell
        .args(["-NoLogo", "-NoProfile", "-NonInteractive"])
        .args(["-ExecutionPolicy", "RemoteSigned", "-Command"])
        .arg(format!("{BEFORE}{text}{AFTER}"));
    alone(&mut shell);
    shell
}

#[cfg(unix)]
fn shell(text: &str) -> Command {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", text]);
    alone(&mut shell);
    shell
}
