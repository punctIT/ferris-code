use std::process::Stdio;
use std::thread::sleep;
use std::time::Duration;

use common::fake::TestFolder;

use crate::SYSTEM;
use crate::tests::run;
use crate::tests::running::shell;
use crate::{Family, set_apart};

#[test]
fn its_programs_share_names_but_never_see_the_users() {
    let test = TestFolder::new("room-names");
    let folder = test.path();
    let of_the_user = format!("ferris-code-test-{}", std::process::id());
    let held = folder.join("held.txt");
    let hold = format!(
        "$m = New-Object Threading.Mutex $false, '{of_the_user}'; 'x' > '{}'; sleep 60",
        held.display()
    );
    let mut user = shell(&hold);
    set_apart(&mut user);
    let mut user = user.stdin(Stdio::null()).spawn().unwrap();
    let family = Family::of(&user).unwrap();
    while !held.exists() {
        sleep(Duration::from_millis(20));
    }
    let look = |name: &str| {
        format!(
            "try {{ [void][Threading.Mutex]::OpenExisting('{name}'); 'seen' }} catch {{ 'no' }}"
        )
    };
    let (code, output) = run(&look(&of_the_user), folder);
    assert!(!output.contains("seen"), "{code} {output}");
    drop(family);
    user.wait().unwrap();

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
