use common::client::Update;
use common::{
    ClientRequest, FolderAccess, FolderInfo, MessageId, PageWish, ServerEvent, SessionId,
};

use crate::desk::{Action, Dialog};
use crate::samples::{A_FOLDER, MAIN, Trial, permission, with};

pub fn folder(access: FolderAccess) -> ServerEvent {
    ServerEvent::FolderRead(FolderInfo {
        path: A_FOLDER.into(),
        access,
        repository: None,
    })
}

#[test]
fn a_folder_is_used_only_after_a_yes() {
    let trial = Trial::connected("trust");
    let open = || Action::OpenFolder(A_FOLDER.into());
    trial.desk.write().act(open());
    trial.hears(folder(FolderAccess::Untrusted));
    assert_eq!(trial.desk.read().folder(), None);
    let Some(Action::Ask(Dialog::Trust(workspace))) = trial.desk.next_wish() else {
        panic!("nobody asked");
    };
    trial.asked();
    trial.desk.write().act(Action::Trust(workspace));
    let asked = trial.asked();
    assert!(
        matches!(&asked[..], [ClientRequest::TrustFolder(folder)] if folder == A_FOLDER),
        "{asked:?}"
    );
    trial.hears(folder(FolderAccess::Trusted));
    assert_eq!(trial.desk.read().folder(), Some(A_FOLDER));
}

#[test]
fn a_folder_that_is_gone_is_not_used() {
    let trial = Trial::connected("gone");
    trial.desk.write().act(Action::OpenFolder(A_FOLDER.into()));
    trial.hears(folder(FolderAccess::Missing));
    let desk = trial.desk.read();
    assert_eq!(desk.folder(), None);
    assert!(desk.has_fresh_note());
}

#[test]
fn questions_ring_the_bell() {
    let trial = Trial::in_session("bell");
    trial.desk.write().rings = false;
    for event in with(permission("npm test")) {
        trial.hears(event);
    }
    assert!(trial.desk.read().rings);
}

#[test]
fn a_page_for_the_model_is_refused_with_words() {
    let trial = Trial::in_session("page");
    trial.asked();
    trial.hears(ServerEvent::PageWanted {
        session: SessionId(MAIN),
        wish: PageWish::default(),
    });
    let asked = trial.asked();
    assert!(
        matches!(&asked[..], [ClientRequest::PageSeen { page: Err(_), .. }]),
        "{asked:?}"
    );
}

#[test]
fn a_deleted_session_leaves_the_screen() {
    let trial = Trial::in_session("deleted");
    trial.hears(ServerEvent::SessionDeleted(SessionId(MAIN)));
    assert_eq!(trial.desk.read().shown, None);
}

#[test]
fn only_what_changed_is_drawn_again() {
    let trial = Trial::in_session("marks");
    let before = trial.desk.read().marks.count();
    trial.hears(ServerEvent::TextDelta {
        session: SessionId(MAIN),
        message: MessageId(2),
        text: " More.".into(),
    });
    let after = trial.desk.read().marks.count();
    assert_ne!(before, after);
    assert!(!trial.desk.write().hear());
    assert_eq!(trial.desk.read().marks.count(), after);
}

#[test]
fn another_version_of_the_service_is_noticed() {
    let trial = Trial::connected("version");
    trial.tells(Update::Incompatible);
    assert!(!trial.desk.read().store.online());
}
