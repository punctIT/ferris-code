use appcui::input::KeyCode;
use common::{AskAbout, AskReply, Question};

use crate::desk::{Action, Desk};
use crate::samples::{Trial, letters, permission, press, with};
use crate::stage::card::{Card, SETTLES};
use crate::stage::composer::Outcome;

fn asks(name: &str, about: AskAbout) -> (Trial, Card) {
    let trial = Trial::in_session(name);
    for event in with(about) {
        trial.hears(event);
    }
    let mut card = Card::default();
    assert!(card.attend(&trial.desk.read(), 80));
    (trial, card)
}

fn later(trial: &Trial) {
    trial.desk.write().skips(SETTLES);
}

fn reply_to(outcome: Outcome) -> AskReply {
    match outcome {
        Outcome::Does(Action::Reply { reply, .. }) => reply,
        other => panic!("no reply: {other:?}"),
    }
}

fn types(card: &mut Card, desk: &Desk, text: &str) {
    for letter in letters(text) {
        assert_eq!(card.key(letter, desk), Outcome::Taken);
    }
}

#[test]
fn a_key_typed_too_soon_allows_nothing() {
    let (trial, mut card) = asks("too-soon", permission("rm -rf build"));
    let enter = press(KeyCode::Enter);
    assert_eq!(card.key(enter, &trial.desk.read()), Outcome::Taken);
    later(&trial);
    let reply = reply_to(card.key(enter, &trial.desk.read()));
    assert_eq!(reply, AskReply::AllowOnce);
}

#[test]
fn numbers_choose_at_once() {
    let (trial, mut card) = asks("numbers", permission("npm test"));
    later(&trial);
    let desk = trial.desk.read();
    let mut choose = |number: &str| {
        let key = letters(number).next().unwrap();
        reply_to(card.key(key, &desk))
    };
    assert_eq!(choose("2"), AskReply::AllowAlways);
    assert_eq!(choose("3"), AskReply::Deny { why: None });
}

#[test]
fn own_words_say_what_to_do_instead() {
    let (trial, mut card) = asks("instead", permission("npm test"));
    later(&trial);
    let desk = trial.desk.read();
    types(&mut card, &desk, "use yarn 2");
    let reply = reply_to(card.key(press(KeyCode::Enter), &desk));
    let why = Some("use yarn 2".to_owned());
    assert_eq!(reply, AskReply::Deny { why });
}

#[test]
fn a_question_takes_an_option_or_words() {
    let question = || {
        AskAbout::Question(Question {
            text: "Which color?".into(),
            options: vec!["Red".into(), "Blue".into()],
        })
    };
    let (trial, mut card) = asks("question", question());
    later(&trial);
    let desk = trial.desk.read();
    card.key(press(KeyCode::Down), &desk);
    let reply = reply_to(card.key(press(KeyCode::Enter), &desk));
    assert_eq!(reply, AskReply::Answer("Blue".into()));
    card.key(press(KeyCode::Down), &desk);
    assert_eq!(card.key(press(KeyCode::Enter), &desk), Outcome::Taken);
    types(&mut card, &desk, "Green");
    let reply = reply_to(card.key(press(KeyCode::Enter), &desk));
    assert_eq!(reply, AskReply::Answer("Green".into()));
}

#[test]
fn an_answered_question_takes_no_more_keys() {
    let (trial, mut card) = asks("answered", permission("npm test"));
    later(&trial);
    trial.loses_the_service();
    trial.desk.write().act(Action::NewSession);
    let desk = trial.desk.read();
    assert_eq!(card.key(press(KeyCode::Enter), &desk), Outcome::Taken);
    assert!(!card.attend(&desk, 80));
}
