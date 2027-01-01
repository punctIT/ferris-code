mod dialogs;

use common::{Activity, ClientRequest, ServerEvent, SessionId};

use crate::desk::{Action, Panel};
use crate::samples::{A_CHAT, MAIN, Trial, a_chat, permission, with};

#[test]
fn everything_has_room_on_a_wide_screen() {
    let trial = Trial::in_session("wide");
    trial.runs(
        170,
        44,
        "Screen.Paint('conversation')
        Keyboard.Press('Ctrl+Home')
        Screen.Paint('conversation from the start')",
    );
    let desk = trial.desk.read();
    assert!(desk.shows_details && desk.shows_sessions);
}

#[test]
fn a_new_session_starts_on_the_beach() {
    let trial = Trial::connected("new");
    trial.runs(
        120,
        36,
        "Screen.Paint('new page')
        Keyboard.TypeText('Make me a small game')
        Screen.Paint('new page with a message')
        Keyboard.Press(Enter)",
    );
    let asked = trial.asked();
    let sent = |request: &ClientRequest| format!("{request:?}").contains("Make me a small game");
    assert!(asked.iter().any(sent), "{asked:?}");
}

#[test]
fn a_command_waits_for_a_yes() {
    let trial = Trial::in_session("ask");
    for event in with(permission("npm install left-pad")) {
        trial.hears(event);
    }
    trial.runs(110, 34, "Screen.Paint('a permission')");
    let asked = format!("{:?}", trial.asked());
    assert!(!asked.contains("Answer"), "{asked}");
}

#[test]
fn letters_go_to_the_message_from_everywhere() {
    let trial = Trial::in_session("letters");
    trial.runs(
        170,
        30,
        "Mouse.Click(10, 28, left)
        Keyboard.TypeText('hello')
        Screen.Paint('typed from the list')
        Keyboard.Press(Enter)",
    );
    let asked = format!("{:?}", trial.asked());
    assert!(asked.contains("hello"), "{asked}");
}

#[test]
fn the_edge_of_a_panel_moves_with_the_mouse() {
    let trial = Trial::in_session("edges");
    let before = trial.desk.read().saved.sessions_width;
    trial.runs(
        170,
        30,
        "Mouse.Press(32, 12, left)
        Mouse.Drag(32, 12, 42, 12)
        Mouse.Release(42, 12, left)
        Screen.Paint('a wider list')",
    );
    let after = trial.desk.read().saved.sessions_width;
    assert_eq!(after, before + 10);
}

#[test]
fn small_screens_have_only_the_conversation() {
    let trial = Trial::in_session("small");
    trial.runs(70, 24, "Screen.Paint('small')");
    assert!(!trial.desk.read().shows_details);
}

#[test]
fn panels_hide_and_come_back() {
    let trial = Trial::in_session("panels");
    trial.runs(
        170,
        30,
        "Keyboard.Press(F8)
        Keyboard.Press(F9)
        Screen.Paint('without panels')",
    );
    let desk = trial.desk.read();
    assert!(!desk.shows_sessions && !desk.shows_details);
    drop(desk);
    trial.desk.write().turn_panel(Panel::Details);
    trial.runs(140, 30, "Screen.Paint('with details')");
    assert!(trial.desk.read().shows_details);
}

#[test]
fn a_panel_without_room_says_so() {
    let trial = Trial::in_session("no-room");
    trial.desk.write().saved.shows_details = false;
    trial.runs(70, 24, "Keyboard.Press(F9)");
    let desk = trial.desk.read();
    assert!(!desk.shows_details && desk.has_fresh_note());
}

#[test]
fn ferris_moves_again_after_a_dialog() {
    let trial = Trial::connected("moves-again");
    trial.desk.write().saved.is_still = false;
    trial.desk.write().store.sessions.clear();
    trial.runs(
        120,
        40,
        "Timer.Tick(1)
        Timer.Assert(running, all)
        Keyboard.Press(F1)
        Timer.Tick(1)
        Timer.Assert(paused, all)
        Keyboard.Press(Escape)
        Timer.Assert(running, all)",
    );
}

#[test]
fn ferris_likes_to_be_pressed() {
    let trial = Trial::connected("poked");
    trial.runs(
        130,
        32,
        "Mouse.Click(70, 12, left)
        Screen.Paint('ferris is happy')",
    );
    assert!(trial.desk.read().ferris.poked.is_some());
}

#[test]
fn every_dialog_opens_and_closes() {
    let trial = Trial::in_session("dialogs");
    trial.runs(
        120,
        40,
        "Keyboard.Press(F1)
        Screen.Paint('help')
        Keyboard.Press(Escape)
        Keyboard.Press(F3)
        Screen.Paint('sessions')
        Keyboard.Press(Escape)
        Keyboard.Press(F4)
        Screen.Paint('models')
        Keyboard.Press(Escape)
        Keyboard.Press(F5)
        Screen.Paint('modes')
        Keyboard.Press(Escape)
        Keyboard.Press(F7)
        Screen.Paint('changes')
        Keyboard.Press(Escape)
        Screen.Paint('after the dialogs')",
    );
    assert_eq!(trial.desk.read().dialogs, 0);
    assert_eq!(trial.desk.read().shown, Some(SessionId(MAIN)));
}

#[test]
fn ferris_works_in_the_chat_and_goes_home_when_it_is_done() {
    let trial = Trial::in_session("works-in-chat");
    let is = |activity| {
        let session = SessionId(MAIN);
        trial.hears(ServerEvent::ActivityChanged { session, activity });
    };
    is(Activity::Working);
    trial.runs(
        170,
        44,
        "Screen.Paint('ferris works in the chat')
        Mouse.Click(38, 35, left)",
    );
    assert!(trial.desk.read().ferris.poked.is_some());
    trial.runs(80, 24, "Screen.Paint('ferris works on a small screen')");
    is(Activity::Idle);
    trial.desk.write().ferris.poked = None;
    trial.runs(170, 44, "Screen.Paint('ferris is home')");
    assert!(trial.desk.read().shows_ferris);
}

#[test]
fn a_key_goes_to_the_chats_and_back() {
    let trial = Trial::in_session("a-key");
    let mode = trial.desk.read().choice().mode;
    trial.runs(
        120,
        34,
        "Keyboard.Press(F6)
        Screen.Paint('new chat')
        Keyboard.Press(Shift+Tab)",
    );
    assert!(trial.desk.read().is_chat());
    assert_eq!(trial.desk.read().choice().mode, mode);
    assert_eq!(trial.desk.read().shown, None);
    trial.desk.write().act(Action::Open(SessionId(A_CHAT)));
    trial.hears(a_chat());
    trial.runs(
        120,
        34,
        "Screen.Paint('in a chat')
        Keyboard.Press(F6)
        Screen.Paint('back to code')",
    );
    let desk = trial.desk.read();
    assert_eq!((desk.is_chat(), desk.shown), (false, Some(SessionId(MAIN))));
}
