use common::{ClientRequest, ServerEvent, SessionId, Workspace};

use crate::desk::work::pictures_in;
use crate::desk::{Action, Command};
use crate::samples::{A_FOLDER, MAIN, Trial, summary};

fn send(trial: &Trial, text: &str) -> Vec<ClientRequest> {
    trial.asked();
    trial.desk.write().act(Action::Send(text.into()));
    trial.asked()
}

#[test]
fn the_first_message_makes_a_session_and_goes_there() {
    let trial = Trial::connected("first");
    trial.desk.write().workspace = Some(Workspace {
        folder: A_FOLDER.into(),
        branch: None,
    });
    let asked = send(&trial, "  Fix the basket  ");
    let [
        ClientRequest::NewSession {
            workspace, title, ..
        },
    ] = &asked[..]
    else {
        panic!("{asked:?}");
    };
    assert_eq!(workspace.as_ref().unwrap().folder, A_FOLDER);
    assert_eq!(title, "Fix the basket");
    assert!(send(&trial, "again").is_empty());

    trial.hears(ServerEvent::SessionCreated(summary(
        40,
        "Fix the basket",
        None,
    )));
    assert_eq!(trial.desk.read().shown, Some(SessionId(40)));
    let asked = trial.asked();
    let goes_there = |request: &ClientRequest| {
        matches!(request, ClientRequest::SendPrompt { session, text, .. }
            if *session == SessionId(40) && text == "Fix the basket")
    };
    assert!(asked.iter().any(goes_there), "{asked:?}");
}

#[test]
fn a_typed_command_is_not_a_message() {
    let trial = Trial::in_session("typed");
    assert!(send(&trial, "/model").is_empty());
    let wish = trial.desk.next_wish();
    assert_eq!(wish, Some(Action::Run(Command::Model)));
}

#[test]
fn words_after_btw_go_to_the_side() {
    let trial = Trial::in_session("aside");
    let asked = send(&trial, "/btw what is a mug");
    let [ClientRequest::StartAside { session, text, .. }] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(
        (*session, text.as_str()),
        (SessionId(MAIN), "what is a mug")
    );
}

#[test]
fn a_message_is_kept_when_the_service_is_away() {
    let trial = Trial::in_session("away");
    trial.loses_the_service();
    assert!(send(&trial, "Do not lose this").is_empty());
    let desk = trial.desk.read();
    assert_eq!(desk.draft.as_deref(), Some("Do not lose this"));
    assert!(desk.has_fresh_note());
}

#[test]
fn a_message_that_waits_for_its_session_comes_back() {
    let trial = Trial::connected("comes-back");
    send(&trial, "Wait for me");
    trial.loses_the_service();
    let desk = trial.desk.read();
    assert_eq!(desk.draft.as_deref(), Some("Wait for me"));
}

#[test]
fn pictures_are_found_by_their_path() {
    let trial = Trial::connected("pictures");
    let path = |name: &str| {
        trial.data().write(name, "not really a picture");
        trial.data().path().join(name).display().to_string()
    };
    let (plain, spaced, text) = (path("one.png"), path("my mug.jpg"), path("notes.txt"));
    let words = format!("look at {plain} and \"{spaced}\" and {text} and {plain}");
    let found = pictures_in(&words);
    let has_spaces = plain.contains(' ');
    let expected = if has_spaces {
        vec![spaced]
    } else {
        vec![plain, spaced]
    };
    assert_eq!(found, expected);
    assert!(pictures_in("one.png is not here").is_empty());
}
