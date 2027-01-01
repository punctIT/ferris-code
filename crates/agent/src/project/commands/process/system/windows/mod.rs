mod error_text;
mod sh_habits;

use std::env;
use std::path::PathBuf;
use std::process::Command;

use crate::project::commands::process::system::windows::sh_habits::in_powershell;

pub use error_text::without_shell_noise;

const QUOTES: [char; 5] = ['\'', '‘', '’', '‚', '‛'];
const PATTERNS: [char; 2] = ['[', ']'];

const BEFORE: &str = "\
$ProgressPreference = 'SilentlyContinue'
$OutputEncoding = [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
";
const AFTER: &str = "
$Host.SetShouldExit($(if ($?) { 0 } elseif ($null -ne $LASTEXITCODE) { $LASTEXITCODE } else { 1 }))";

pub fn shell(text: &str) -> Command {
    let windows = env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);
    let mut shell = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    let text = in_powershell(text);
    shell
        .args(["-NoLogo", "-NoProfile", "-NonInteractive"])
        .args(["-ExecutionPolicy", "RemoteSigned", "-Command"])
        .arg(format!("{BEFORE}{text}{AFTER}"));
    shell
}

pub fn in_folder(folder: &str, text: &str) -> String {
    let mut place = String::with_capacity(folder.len());
    for c in folder.chars() {
        if QUOTES.contains(&c) {
            place.push(c);
        } else if PATTERNS.contains(&c) {
            place.push('`');
        }
        place.push(c);
    }
    format!("cd '{place}'; {text}")
}

pub fn about_shell() -> &'static str {
    "with Windows PowerShell 5.1, so with its commands and not those of sh: Select-String, not grep"
}
