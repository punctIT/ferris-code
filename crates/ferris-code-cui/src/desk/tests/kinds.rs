use common::{
    ClientRequest, FolderAccess, PermissionMode, ServerEvent, SessionId, SessionKind, Workspace,
};

use crate::desk::tests::hearing::folder;
use crate::desk::{Action, Command, Desk, Scope};
use crate::samples::{A_CHAT, A_FOLDER, MAIN, Trial, summary};

const TIDES: SessionId = SessionId(A_CHAT);

fn act(trial: &Trial, action: Action) {
    trial.desk.write().act(action);
}

fn at(trial: &Trial) -> (SessionKind, Option<SessionId>) {
    let desk = trial.desk.read();
    (desk.kind, desk.shown)
}

fn offered(kind: SessionKind, in_session: bool, desk: &Desk) -> Vec<&'static str> {
    let scope = Scope {
        kind,
        in_session,
        in_folder: false,
        mode: PermissionMode::default(),
    };
    let commands = Command::offered(desk.prompts(), scope);
    commands.map(Command::name).collect()
}

#[test]
fn each_side_remembers_where_it_was() {
    let trial = Trial::in_session("sides");
    act(&trial, Action::SwapKind);
    assert_eq!(at(&trial), (SessionKind::Chat, None));
    act(&trial, Action::Open(TIDES));
    act(&trial, Action::SwapKind);
    assert_eq!(at(&trial), (SessionKind::Code, Some(SessionId(MAIN))));
    act(&trial, Action::Run(Command::Chat));
    assert_eq!(at(&trial), (SessionKind::Chat, Some(TIDES)));
    trial.hears(ServerEvent::SessionDeleted(SessionId(MAIN)));
    act(&trial, Action::SetKind(SessionKind::Code));
    assert_eq!(at(&trial), (SessionKind::Code, None));
}

#[test]
fn opening_a_session_goes_to_its_side() {
    let trial = Trial::in_session("goes-along");
    act(&trial, Action::Open(TIDES));
    assert_eq!(at(&trial), (SessionKind::Chat, Some(TIDES)));
    act(&trial, Action::NewIn(A_FOLDER.into()));
    assert_eq!(at(&trial), (SessionKind::Code, None));
    trial.hears(folder(FolderAccess::Trusted));
    assert_eq!(trial.desk.read().folder(), Some(A_FOLDER));
}

#[test]
fn a_chat_starts_without_a_folder() {
    let trial = Trial::connected("no-folder");
    trial.desk.write().workspace = Some(Workspace {
        folder: A_FOLDER.into(),
        branch: None,
    });
    act(&trial, Action::SetKind(SessionKind::Chat));
    assert_eq!(trial.desk.read().folder(), None);
    trial.asked();
    act(&trial, Action::Send("Why is the sky blue?".into()));
    let asked = trial.asked();
    let [
        ClientRequest::NewSession {
            kind, workspace, ..
        },
    ] = &asked[..]
    else {
        panic!("{asked:?}");
    };
    assert_eq!((*kind, workspace), (SessionKind::Chat, &None));
    trial.hears(ServerEvent::SessionCreated(summary(40, "Sky", None)));
    assert_eq!(at(&trial), (SessionKind::Chat, Some(SessionId(40))));
    act(&trial, Action::SetKind(SessionKind::Code));
    assert_eq!(trial.desk.read().folder(), Some(A_FOLDER));
}

#[test]
fn a_chat_has_no_modes_and_no_commands_about_files() {
    let trial = Trial::connected("no-files");
    act(&trial, Action::SetKind(SessionKind::Chat));
    let before = trial.desk.read().choice().mode;
    act(&trial, Action::NextMode);
    let desk = trial.desk.read();
    assert_eq!(desk.choice().mode, before);
    for in_session in [false, true] {
        let chat = offered(SessionKind::Chat, in_session, &desk);
        for name in ["chat", "folder", "mode", "team", "changes"] {
            assert!(!chat.contains(&name), "{name}: {chat:?}");
        }
        assert!(chat.contains(&"code") && chat.contains(&"model"));
        let code = offered(SessionKind::Code, in_session, &desk);
        assert!(code.contains(&"chat") && code.contains(&"mode") && !code.contains(&"code"));
    }
}

#[test]
fn a_menu_says_what_a_chat_does_not_have() {
    let trial = Trial::connected("menu");
    act(&trial, Action::SetKind(SessionKind::Chat));
    let mut desk = trial.desk.write();
    for command in [Command::Mode, Command::Changes, Command::Team] {
        assert_eq!(desk.act(Action::Run(command)), None);
    }
    assert!(desk.act(Action::Run(Command::Model)).is_some());
}
