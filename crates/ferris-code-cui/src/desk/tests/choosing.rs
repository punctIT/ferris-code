use common::{ClientRequest, Effort, PermissionMode};

use crate::desk::{Action, Command, Dialog, Saved};
use crate::samples::Trial;

#[test]
fn a_session_keeps_its_own_model() {
    let trial = Trial::in_session("models");
    trial.asked();
    trial.desk.write().act(Action::ChooseModel("small".into()));
    let asked = trial.asked();
    assert!(
        matches!(&asked[..], [ClientRequest::Choose { choice, .. }] if choice.model == "small"),
        "{asked:?}"
    );
    assert_eq!(trial.desk.read().choice().model, "small");
    let saved = Saved::read(trial.data().path());
    assert_eq!(saved.model, "small");
}

#[test]
fn an_effort_turns_thinking_on() {
    let trial = Trial::in_session("effort");
    let mut desk = trial.desk.write();
    desk.act(Action::Run(Command::Thinking));
    assert!(!desk.choice().thinking);
    desk.act(Action::ChooseEffort(Some(Effort::High)));
    let choice = desk.choice();
    assert_eq!((choice.thinking, choice.effort), (true, Some(Effort::High)));
}

#[test]
fn full_auto_is_never_reached_by_accident() {
    let trial = Trial::in_session("auto");
    let mut desk = trial.desk.write();
    for _ in 0..PermissionMode::ALL.len() {
        assert_eq!(desk.act(Action::NextMode), None);
        assert!(!desk.choice().mode.never_asks());
    }
    let full = || Action::SetMode(PermissionMode::FullAuto);
    assert_eq!(desk.act(full()), Some(Dialog::FullAuto));
    assert!(!desk.choice().mode.never_asks());
    desk.act(Action::UseFullAuto);
    assert!(desk.choice().mode.never_asks());
    desk.act(Action::NextMode);
    assert!(!desk.choice().mode.never_asks());
}

#[test]
fn a_folded_group_stays_folded() {
    let trial = Trial::connected("folds");
    let mut desk = trial.desk.write();
    desk.act(Action::Fold("garden/".into()));
    assert!(desk.is_folded("garden/"));
    assert!(
        Saved::read(trial.data().path())
            .folded
            .contains(&"garden/".to_owned())
    );
    desk.act(Action::Fold("garden/".into()));
    assert!(!desk.is_folded("garden/"));
}
