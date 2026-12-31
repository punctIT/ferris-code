use appcui::graphics::Rect;
use appcui::input::KeyCode;

use crate::desk::{Action, Command, Desk};
use crate::samples::{Trial, letters, press, with_ctrl, with_shift};
use crate::stage::composer::{Composer, Outcome};

fn types(composer: &mut Composer, desk: &Desk, text: &str) {
    for letter in letters(text) {
        assert_eq!(composer.key(letter), Outcome::Taken);
        composer.lay_out(desk, Rect::with_size(0, 0, 60, 3));
    }
}

fn text(composer: &Composer) -> &str {
    composer.buffer.text()
}

#[test]
fn enter_sends_and_shift_enter_writes_a_line() {
    let trial = Trial::in_session("enter");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "one");
    assert_eq!(composer.key(with_shift(KeyCode::Enter)), Outcome::Taken);
    types(&mut composer, &desk, "two\\");
    assert_eq!(composer.key(press(KeyCode::Enter)), Outcome::Taken);
    types(&mut composer, &desk, "three");
    assert_eq!(composer.height(60), 6);
    composer.breathe(true);
    assert_eq!(composer.height(60), 7);
    let sent = composer.key(press(KeyCode::Enter));
    assert_eq!(sent, Outcome::Does(Action::Send("one\ntwo\nthree".into())));
    assert!(composer.is_empty());
    assert_eq!(composer.key(press(KeyCode::Enter)), Outcome::Taken);
}

#[test]
fn earlier_messages_come_back_with_the_arrows() {
    let trial = Trial::in_session("history");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    for message in ["first", "second"] {
        types(&mut composer, &desk, message);
        composer.key(press(KeyCode::Enter));
    }
    composer.key(press(KeyCode::Up));
    assert_eq!(text(&composer), "second");
    composer.key(press(KeyCode::Up));
    assert_eq!(text(&composer), "first");
    composer.key(press(KeyCode::Down));
    composer.key(press(KeyCode::Down));
    assert_eq!(text(&composer), "");
    types(&mut composer, &desk, "a draft");
    composer.key(press(KeyCode::Up));
    assert_eq!(text(&composer), "a draft");
}

#[test]
fn a_slash_offers_commands() {
    let trial = Trial::in_session("slash");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "/mod");
    let names: Vec<_> = composer
        .entries
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names[..2], ["model", "mode"], "{names:?}");
    let chosen = composer.key(press(KeyCode::Enter));
    assert_eq!(chosen, Outcome::Does(Action::Run(Command::Model)));
    assert!(composer.is_empty());
}

#[test]
fn a_command_that_wants_words_waits_for_them() {
    let trial = Trial::in_session("words");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "/bt");
    assert_eq!(composer.key(press(KeyCode::Enter)), Outcome::Taken);
    assert_eq!(text(&composer), "/btw ");
}

#[test]
fn agents_are_called_by_name() {
    let trial = Trial::in_session("mention");
    trial.has_everything();
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "ask @rev");
    assert_eq!(composer.entries.len(), 1);
    assert_eq!(composer.key(press(KeyCode::Tab)), Outcome::Taken);
    assert_eq!(text(&composer), "ask @reviewer ");
}

#[test]
fn escape_closes_the_list_but_keeps_the_words() {
    let trial = Trial::in_session("escape");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "/the");
    let open = composer.height(60);
    assert_eq!(composer.key(press(KeyCode::Escape)), Outcome::Taken);
    composer.lay_out(&desk, Rect::with_size(0, 0, 60, 3));
    assert!(composer.height(60) < open);
    assert_eq!(text(&composer), "/the");
    assert_eq!(composer.key(press(KeyCode::Escape)), Outcome::Ignored);
}

#[test]
fn a_draft_that_comes_back_does_not_erase_new_words() {
    let trial = Trial::in_session("draft");
    let desk = trial.desk.read();
    let mut composer = Composer::default();
    types(&mut composer, &desk, "new");
    composer.give_back("old".into());
    assert_eq!(text(&composer), "old\nnew");
    composer.key(with_ctrl(KeyCode::A));
    assert_eq!(composer.selected(), Some("old\nnew"));
}
