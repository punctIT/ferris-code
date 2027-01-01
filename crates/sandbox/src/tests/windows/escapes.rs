use std::env;
use std::path::Path;
use std::process::Stdio;
use std::sync::OnceLock;
use std::thread::{scope, sleep};
use std::time::Duration;

use common::connection::pipe;
use common::fake::TestFolder;

use crate::tests::run;
use crate::tests::running::shell;
use crate::{Family, set_apart};

const CALLS: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class N {
[DllImport("kernel32")] public static extern IntPtr OpenProcess(uint a, bool i, int p);
[DllImport("user32")] public static extern IntPtr OpenWindowStation(string n, bool i, uint a);
[DllImport("user32")] public static extern IntPtr GetShellWindow();
[DllImport("advapi32", CharSet = CharSet.Unicode)] public static extern bool CredEnumerate(string f, int g, out int c, out IntPtr p); }'
"#;

fn is_refused(what: &str, text: &str, folder: &Path) {
    let whole = format!("{CALLS}\n{text}\n'it got through'; exit 0");
    let (code, output) = run(&whole, folder);
    assert!(
        code != 0 && !output.contains("it got through"),
        "{what}: {output}"
    );
    assert!(!output.contains("CS0"), "{what}: {output}");
}

#[test]
fn other_programs_and_the_screen_are_out_of_reach() {
    let test = TestFolder::new("room-others");
    let folder = test.path();
    let mut other = shell("Start-Sleep 60");
    set_apart(&mut other);
    let mut other = other.stdin(Stdio::null()).spawn().unwrap();
    let family = Family::of(&other).unwrap();
    let pid = other.id();
    let opens = |rights: u32| {
        format!("if ([N]::OpenProcess({rights}, $false, {pid}) -eq [IntPtr]::Zero) {{ exit 1 }}")
    };
    scope(|scope| {
        for (what, text) in [
            ("reading memory", opens(0x10)),
            ("writing memory", opens(0x28)),
            ("starting a thread", opens(0x2)),
            ("ending it", opens(0x1)),
            ("taking its handles", opens(0x40)),
            (
                "the user's screen",
                "if ([N]::OpenWindowStation('WinSta0', $false, 0x37F) -eq [IntPtr]::Zero) { exit 1 }".into(),
            ),
            (
                "the user's windows",
                "if ([N]::GetShellWindow() -eq [IntPtr]::Zero) { exit 1 }".into(),
            ),
            (
                "saved passwords",
                "$c = 0; $p = [IntPtr]::Zero; if (-not [N]::CredEnumerate($null, 0, [ref]$c, [ref]$p)) { exit 1 }".into(),
            ),
            (
                "the scheduler",
                "$s = New-Object -ComObject Schedule.Service; $s.Connect(); $s.GetFolder('\\').GetTasks(0).Count".into(),
            ),
            (
                "starting through the system",
                "if (([wmiclass]'Win32_Process').Create('cmd /c exit').ReturnValue -ne 0) { exit 1 }".into(),
            ),
            (
                "the registry",
                "New-Item HKCU:\\Software\\ferris-code-test".into(),
            ),
        ] {
            scope.spawn(move || is_refused(what, &text, folder));
        }
    });
    assert!(other.try_wait().unwrap().is_none());
    drop(family);
    other.wait().unwrap();
}

#[test]
fn the_file_manager_starts_nothing_for_it() {
    let test = TestFolder::new("room-explorer");
    test.write("app/a.txt", "");
    let text = "$o = [Activator]::CreateInstance([Type]::GetTypeFromCLSID('9BA05972-F6A8-11CF-A442-00A0C90A8F39')); $w = 0; $d = $o.FindWindowSW(0, 0, 8, [ref]$w, 1); $d.Document.Application.ShellExecute('cmd.exe', \"/c echo x> `\"$((Resolve-Path ..).Path)\\out.txt`\"\", '', '', 0)";
    is_refused("the file manager", text, &test.path().join("app"));
    sleep(Duration::from_millis(500));
    assert!(!test.path().join("out.txt").exists());
}

#[test]
fn the_service_does_not_hear_it() {
    let test = TestFolder::new("room-service");
    let name = format!("ferris-code-test-{}-lock", std::process::id());
    let listener = pipe::listen(&name).unwrap();
    let text = format!(
        "$p = New-Object IO.Pipes.NamedPipeClientStream '.', '{name}', InOut; $p.Connect(1500); $p.WriteByte(1)"
    );
    is_refused("the service", &text, test.path());
    drop(listener);
}

#[test]
fn it_has_a_home_of_its_own_and_no_secrets() {
    static HOME: OnceLock<String> = OnceLock::new();
    let real = HOME.get_or_init(|| env::var("USERPROFILE").unwrap());
    let test = TestFolder::new("room-home");
    let (code, output) = run(
        "'x' > ~/a.txt; 'y' > $env:APPDATA/b.txt; $env:USERPROFILE",
        test.path(),
    );
    assert!(
        code == 0 && !output.is_empty() && output != *real,
        "{output}"
    );
    for text in [
        format!("Get-ChildItem -Force '{real}'"),
        format!("Set-Content '{real}\\ferris-lock-test.txt' x"),
    ] {
        is_refused("the user's home", &text, test.path());
    }
}
