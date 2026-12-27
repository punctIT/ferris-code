use std::thread::sleep;
use std::time::Duration;

use crate::fake::TestFolder;
use crate::project::commands::project_lock::SYSTEM;
use crate::project::commands::project_lock::tests::run;
use crate::project::commands::{Reach, Running};

#[test]
fn its_programs_share_names_but_never_see_the_users() {
    let test = TestFolder::new("room-names");
    let folder = test.path();
    let of_the_user = format!("ferris-code-test-{}", std::process::id());
    let hold = format!("$m = New-Object Threading.Mutex $false, '{of_the_user}'; 'held'; sleep 60");
    let user = Running::start(&hold, folder, Reach::Everything).unwrap();
    while user.last_lines(1).is_empty() {
        sleep(Duration::from_millis(20));
    }
    let look = |name: &str| {
        format!(
            "try {{ [void][Threading.Mutex]::OpenExisting('{name}'); 'seen' }} catch {{ 'no' }}"
        )
    };
    let (code, output) = run(&look(&of_the_user), folder);
    assert!(!output.contains("seen"), "{code} {output}");
    user.stop();

    if !(SYSTEM.shares_names)() {
        return;
    }
    let own = format!("{of_the_user}-inside");
    let text = format!(
        "$m = New-Object Threading.Mutex $false, '{own}'; powershell -NoProfile -Command \"{}\"",
        look(&own)
    );
    let (code, output) = run(&text, folder);
    assert!(code == 0 && output.contains("seen"), "{code} {output}");
}
