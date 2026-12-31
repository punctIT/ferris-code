use common::{ProcessId, ProviderKind, SessionId};

use crate::desk::{Action, Dialog};
use crate::samples::{MAIN, Trial};

fn opens(name: &str, dialog: Dialog, script: &str) -> Trial {
    let trial = Trial::in_session(name);
    trial.has_everything();
    trial.asked();
    trial.desk.wish(Action::Ask(dialog));
    trial.runs(120, 40, &format!("Screen.Paint('{name}')\n{script}"));
    assert_eq!(trial.desk.read().dialogs, 0, "{name} stayed open");
    trial
}

const CLOSE: &str = "Keyboard.Press(Escape)";

#[test]
fn every_page_can_be_read_and_closed() {
    let pages = [
        ("providers", Dialog::Providers),
        ("usage", Dialog::Usage),
        ("agents", Dialog::Agents),
        ("skills", Dialog::Skills),
        ("servers", Dialog::Servers),
        ("team", Dialog::Team),
        ("process", Dialog::Process(ProcessId(1))),
        ("efforts", Dialog::Efforts),
        ("folders", Dialog::Folder),
    ];
    for (name, dialog) in pages {
        opens(name, dialog, CLOSE);
    }
}

#[test]
fn a_key_is_saved_and_never_shown() {
    let trial = opens(
        "a key",
        Dialog::Provider(ProviderKind::Mistral),
        "Keyboard.TypeText('secret-key')
        Screen.Paint('a key is written')
        Keyboard.Press(Enter)
        Keyboard.Press(Escape)",
    );
    let asked = format!("{:?}", trial.asked());
    assert!(asked.contains("UpdateProvider"), "{asked}");
}

#[test]
fn a_session_gets_a_new_name() {
    let session = SessionId(MAIN);
    let trial = opens(
        "rename",
        Dialog::Rename(session, "Fix the total".into()),
        "Keyboard.Press('Ctrl+A')
        Keyboard.TypeText('Basket')
        Screen.Paint('renamed')
        Keyboard.Press(Enter)",
    );
    let asked = format!("{:?}", trial.asked());
    assert!(asked.contains("Basket"), "{asked}");
}

#[test]
fn a_name_longer_than_its_line_can_be_changed_at_both_ends() {
    let session = SessionId(MAIN);
    let long = "word ".repeat(30);
    let trial = opens(
        "long name",
        Dialog::Rename(session, long.trim().into()),
        "Keyboard.Press(Home)
        Keyboard.TypeText('First ')
        Screen.Paint('the start of a long name')
        Keyboard.Press(End)
        Keyboard.Press('Ctrl+Backspace')
        Keyboard.TypeText('last')
        Screen.Paint('the end of a long name')
        Keyboard.Press(Enter)",
    );
    let asked = format!("{:?}", trial.asked());
    let expected = format!("First {}last", "word ".repeat(29));
    assert!(asked.contains(&expected), "{asked}");
}

#[test]
fn what_cannot_be_undone_is_asked_about() {
    let session = SessionId(MAIN);
    let delete = || Dialog::Delete(session, "Fix the total".into());
    let trial = opens("delete", delete(), "Keyboard.Press(Enter)");
    let asked = format!("{:?}", trial.asked());
    assert!(!asked.contains("DeleteSession"), "{asked}");

    let trial = opens("delete it", delete(), "Keyboard.Press('Alt+D')");
    let asked = format!("{:?}", trial.asked());
    assert!(asked.contains("DeleteSession"), "{asked}");
}

#[test]
fn full_auto_needs_a_yes() {
    let mode = |script: &str| {
        let trial = opens("full auto", Dialog::FullAuto, script);
        let mode = trial.desk.read().choice().mode;
        mode.never_asks()
    };
    assert!(!mode(CLOSE));
    assert!(!mode("Keyboard.Press(Enter)"));
    assert!(mode("Keyboard.Press('Alt+T')"));
}
