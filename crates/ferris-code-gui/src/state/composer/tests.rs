use common::{Abilities, Origin, SubagentKind};

use super::*;
use crate::state::composer::suggestions::Typed;

fn only(text: &str) -> Written {
    Written {
        text: text.into(),
        pictures: Vec::new(),
    }
}

#[test]
fn a_waiting_message_comes_back_before_the_draft() {
    let mut composer = ComposerState::default();
    composer.take_back(only("Be brief"));
    assert_eq!(composer.text, "Be brief");
    composer.take_back(Written {
        pictures: vec!["/shot.png".into()],
        ..only("In French")
    });
    assert!(composer.shows_pictures());
    assert_eq!(composer.text, "In French\nBe brief");
    assert_eq!(composer.suggestions.cursor, Some(9));
}

#[test]
fn attachments_become_mentions() {
    let mut composer = ComposerState {
        text: "  Explain these  ".into(),
        ..Default::default()
    };
    composer.attach("/work/app/src/main.rs".into());
    composer.attach("/work/app/src/main.rs".into());
    composer.attach("/home/me/my notes.txt".into());
    composer.attach("/home/me/Shot.PNG".into());
    let expected = Written {
        pictures: vec!["/home/me/Shot.PNG".into()],
        ..only("Explain these\n\n@src/main.rs @\"/home/me/my notes.txt\"")
    };
    assert_eq!(composer.take_message(Some("/work/app")), Some(expected));
    assert!(composer.is_empty());
    assert_eq!(composer.take_message(None), None);
}

#[test]
fn an_agent_is_named_where_the_cursor_is() {
    let known = ["explore", "reviewer"].map(|name| AgentInfo {
        kind: SubagentKind::Own(name.into()),
        description: String::new(),
        can: Abilities::default(),
        model: None,
        origin: Origin::Project,
        file: None,
    });
    for (before, cursor, after, then) in [
        ("@rev", 4, "@reviewer ", 10),
        ("Țap, ask @re now", 12, "Țap, ask @reviewer now", 19),
        ("@re\nnow", 1, "@reviewer \nnow", 10),
        ("ask @renow", 7, "ask @reviewer now", 14),
        ("@explore now", 2, "@reviewer now", 10),
    ] {
        let mut composer = ComposerState {
            text: before.into(),
            ..Default::default()
        };
        let typed = Typed::at(before, Some(cursor)).unwrap();
        composer.suggestions.follow(&typed, 1);
        composer.name_agent("reviewer", &known);
        assert_eq!(composer.text, after);
        assert_eq!(composer.suggestions.cursor, Some(then));
    }
}

#[test]
fn a_message_can_be_only_files() {
    let mut composer = ComposerState::default();
    composer.attach("/a.rs".into());
    assert_eq!(composer.take_message(None), Some(only("@/a.rs")));
}

#[test]
fn recent_folders_are_unique_and_newest_first() {
    let mut composer = ComposerState::default();
    for folder in ["/a", "/b", "/c", "/a", "/d", "/e", "/f"] {
        let workspace = Workspace {
            folder: folder.into(),
            branch: None,
        };
        composer.open_folder(workspace);
    }
    assert_eq!(composer.recent, ["/f", "/e", "/d", "/a", "/c"]);
    assert_eq!(composer.workspace.unwrap().folder, "/f");
}

#[test]
fn a_folder_shows_up_only_once_it_is_trusted() {
    let info = |access| FolderInfo {
        path: "/new".into(),
        access,
        repository: None,
    };
    let new = Workspace {
        folder: "/new".into(),
        branch: None,
    };
    let mut composer = ComposerState {
        opening: Some(new.clone()),
        ..Default::default()
    };
    assert_eq!(
        composer.hear_about(info(FolderAccess::Untrusted)),
        FolderAnswer::NeedsTrust(new.clone())
    );
    assert_eq!(composer.workspace, None);
    assert!(composer.recent.is_empty());

    composer.opening = Some(new.clone());
    let answer = composer.hear_about(info(FolderAccess::Trusted));
    assert_eq!(answer, FolderAnswer::Settled);
    assert_eq!(composer.workspace, Some(new.clone()));

    composer.leave_folder();
    assert_eq!(composer.workspace, None);
    composer.hear_about(info(FolderAccess::Trusted));
    assert_eq!(composer.workspace, None);

    composer.opening = Some(new);
    let answer = composer.hear_about(info(FolderAccess::Missing));
    assert_eq!(answer, FolderAnswer::Missing);
    assert!(composer.recent.is_empty() && composer.workspace.is_none());
}

#[test]
fn branches_belong_to_the_folder_that_was_asked_about() {
    let repository = |branch: &str| {
        Some(Repository {
            root: "/a".into(),
            branch: Some(branch.into()),
            branches: vec!["main".into(), "dev".into()],
        })
    };
    let mut composer = ComposerState::default();
    composer.open_folder(Workspace {
        folder: "/a".into(),
        branch: None,
    });
    composer.learn("/b", repository("dev"));
    assert!(composer.branches.is_empty());
    composer.learn("/a", repository("dev"));
    assert_eq!(
        composer.workspace.as_ref().unwrap().branch.as_deref(),
        Some("dev")
    );
    composer.learn("/a", repository("main"));
    assert_eq!(
        composer.workspace.as_ref().unwrap().branch.as_deref(),
        Some("main")
    );
    composer.learn("/a", None);
    assert_eq!(composer.workspace.unwrap().branch, None);
}
