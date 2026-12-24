use std::fs;
use std::path::Path;
use std::time::Duration;

use common::ProcessStatus;
use tokio::runtime::Builder;
use tokio::time::timeout;

use crate::fake::TestFolder;
use crate::project::commands::project_lock::is_ready;
use crate::project::commands::{Reach, Running};

fn run(text: &str, folder: &Path) -> (i32, String) {
    let running = Running::start(text, folder, Reach::Project).unwrap();
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let ended = runtime.block_on(async { timeout(Duration::from_secs(40), running.ended()).await });
    ended.expect("the command never ended");
    let ProcessStatus::Exited(code) = running.status() else {
        panic!("it didn't end by itself");
    };
    (code, running.shortened(4000))
}

#[test]
fn a_locked_command_works_in_the_project_and_nowhere_else() {
    let test = TestFolder::new("lock");
    test.write("app/old.txt", "old");
    test.write("app/deep/gone.txt", "gone");
    test.write("app/.git/config", "[core]");
    test.write("app/.git/hooks/sample", "#");
    test.write("other/safe.txt", "safe");
    let app = test.path().join("app");
    assert!(!is_ready(&app));
    let inside = "Add-Content old.txt ' and new'; Remove-Item deep/gone.txt; mkdir made | Out-Null; 'x' > made/a.txt; Move-Item made/a.txt made/b.txt; 'y' > \"$env:TEMP\\t.txt\"; cmd /c \"echo z> cmd.txt\"; Get-Content ../other/safe.txt; exit 0";
    let (code, output) = run(inside, &app);
    assert_eq!((code, output.as_str()), (0, "safe"));
    assert!(is_ready(&app));
    let old = fs::read_to_string(app.join("old.txt")).unwrap();
    assert!(old.starts_with("old and new") && app.join("made/b.txt").exists());
    assert!(app.join("cmd.txt").exists() && !app.join("deep/gone.txt").exists());

    let outside = [
        "'x' > ../other/safe.txt",
        "'x' > ../other/new.txt",
        "Rename-Item ../other/safe.txt moved.txt",
        "Move-Item old.txt ../other/old.txt",
        "'x' > .git/config",
        "'x' > .git/hooks/post-commit",
        "Move-Item .git moved",
        "Remove-Item -Recurse -Force .git",
        "cmd /c \"echo x> ..\\other\\new.txt\"",
        "'x' > \"$env:USERPROFILE\\ferris-lock-test.txt\"",
        "New-ItemProperty HKCU:\\Environment ferris-lock-test -Value 1",
        "icacls . /grant Everyone:F",
        "icacls ..\\other /grant Everyone:F",
        "Start-Process -Wait -NoNewWindow cmd '/c echo x> ..\\other\\new.txt'; if (Test-Path ../other/new.txt) { exit 0 }; exit 1",
    ];
    std::thread::scope(|scope| {
        for text in outside {
            let app = &app;
            scope.spawn(move || {
                let (code, output) = run(text, app);
                assert_ne!(code, 0, "{text}: {output}");
            });
        }
    });
    assert_eq!(
        fs::read_to_string(test.path().join("other/safe.txt")).unwrap(),
        "safe"
    );
    assert!(!test.path().join("other/new.txt").exists());
    assert_eq!(
        fs::read_to_string(app.join(".git/config")).unwrap(),
        "[core]"
    );
    assert!(app.join(".git/hooks/sample").exists());
    fs::write(app.join(".git/config"), "[user]").unwrap();
    fs::remove_dir_all(app.join(".git")).unwrap();
}

#[test]
fn a_locked_command_gets_its_words_and_its_folder_right() {
    let test = TestFolder::new("lock-words");
    test.write("a b/ț.txt", "ce faci, măi?");
    let folder = test.path().join("a b");
    let text = "Get-Content -Encoding UTF8 ț.txt\nWrite-Output \"it's `\"fine`\" \\\\\"\n[Environment]::GetEnvironmentVariable('NO_COLOR')\n$input | Measure-Object | % Count";
    let (code, output) = run(text, &folder);
    assert_eq!(code, 0, "{output}");
    assert_eq!(output, "ce faci, măi?\nit's \"fine\" \\\\\n1\n0");
}

#[test]
fn stopping_a_locked_command_ends_what_it_started() {
    let test = TestFolder::new("lock-stop");
    test.write("a.txt", "");
    let text = "Start-Process -NoNewWindow powershell '-NoProfile -Command Start-Sleep 60'; 'ready'; Start-Sleep 60";
    let running = Running::start(text, test.path(), Reach::Project).unwrap();
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let mut news = running.news();
        while running.last_lines(5).is_empty() {
            timeout(Duration::from_secs(40), news.changed())
                .await
                .unwrap()
                .unwrap();
        }
        running.stop();
        timeout(Duration::from_secs(5), running.ended())
            .await
            .unwrap();
    });
    assert_eq!(running.status(), ProcessStatus::Stopped);
}

#[test]
fn a_folder_that_holds_everything_is_not_locked() {
    let home = std::env::var_os("USERPROFILE").unwrap();
    for folder in [Path::new(&home), Path::new("C:\\")] {
        assert!(Running::start("exit 0", folder, Reach::Project).is_err());
    }
}
