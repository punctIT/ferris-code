mod choosing;
mod hearing;
mod kinds;
mod sending;

use common::{PermissionMode, SessionKind};

use crate::desk::{Command, Scope};
use crate::samples::Trial;

fn scope(in_session: bool) -> Scope {
    Scope {
        kind: SessionKind::Code,
        in_session,
        in_folder: true,
        mode: PermissionMode::AskBeforeEdits,
    }
}

#[test]
fn commands_are_offered_where_they_make_sense() {
    let trial = Trial::connected("offers");
    let desk = trial.desk.read();
    let typed = |text, in_session| Command::typed(text, desk.prompts(), scope(in_session));
    assert_eq!(typed("/rename", true), Some(Command::Rename));
    assert_eq!(typed("/rename", false), None);
    assert_eq!(typed("/folder", false), Some(Command::Folder));
    assert_eq!(typed("/folder", true), None);
    assert_eq!(typed("/usage ", false), Some(Command::Usage));
    assert_eq!(typed("what does /usage do", true), None);
    assert_eq!(typed("/etc/hosts is wrong", true), None);
}

#[test]
fn every_command_has_its_own_name() {
    let mut names: Vec<_> = Command::ALL.iter().map(|command| command.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), Command::ALL.len());
    let ends = |command: &&Command| command.description().ends_with('.');
    assert_eq!(Command::ALL.iter().find(ends), None);
}
