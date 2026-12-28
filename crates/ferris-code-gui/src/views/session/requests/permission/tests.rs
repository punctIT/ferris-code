use super::*;

fn asked(kind: ToolKind, concern: Concern) -> Permission {
    Permission {
        kind,
        target: String::new(),
        concern,
        preview: ToolOutput::None,
    }
}

#[test]
fn a_page_for_the_user_is_not_said_to_reach_the_model() {
    for concern in [Concern::OpensSite, Concern::OpensNearby] {
        let read = asked(ToolKind::Web, concern);
        let shown = asked(ToolKind::Show, concern);
        assert!(reason(&read).contains("sent to the model"));
        assert!(reason(&shown).contains("Only you see"));
        assert!(longer_yes(&shown).0.contains("read"));
        assert_eq!(longer_yes(&shown).1, longer_yes(&read).1);
    }
}

#[test]
fn only_what_is_exactly_known_can_be_allowed_for_good() {
    let always = |concern| longer_yes(&asked(ToolKind::Web, concern)).1 == AskReply::AllowAlways;
    assert!(always(Concern::RunsCommand) && always(Concern::RunsLocked));
    assert!(always(Concern::RunsOnline) && always(Concern::WantsInternet));
    assert!(always(Concern::StartsServer) && always(Concern::UsesServer));
    assert!(always(Concern::OpensSite) && !always(Concern::OpensNearby));
    assert!(!always(Concern::ChangesFiles) && !always(Concern::UsesPage));
    assert!(!always(Concern::OutsideFolder));
    assert!(!always(Concern::MayHoldSecrets));
}

#[test]
fn a_command_says_what_it_could_do() {
    let permission = asked(ToolKind::Command, Concern::RunsCommand);
    let why = reason(&permission);
    assert!(why.contains("your rights") && why.contains("can't be undone"));
    let again = asked(ToolKind::Command, Concern::LockStoppedIt);
    assert!(title(&again).contains("without the sandbox"));
    assert!(reason(&again).contains("your rights"));
    assert_eq!(longer_yes(&again).1, AskReply::AllowAlways);
}
