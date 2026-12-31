use common::Workspace;

use super::*;
use crate::samples::{A_FOLDER, Trial};

fn pressed(trial: &Trial, width: u32, words: &str) -> Option<Action> {
    let home = Home::of(&trial.desk.read(), width, 32, 3);
    let row = home.folder.text();
    assert!(row.contains(words), "{row}");
    assert!(width_of(&row) < width as usize, "{row}");
    let before = width_of(row.split(words).next()?) as i32;
    home.act_at(home.start_of(&home.folder) + before, home.words() + FOLDER)
}

#[test]
fn the_folder_can_be_chosen_and_left() {
    let trial = Trial::connected("home");
    let choose = pressed(&trial, 100, "Choose a folder");
    assert_eq!(choose, Some(Action::Run(Command::Folder)));
    trial.desk.write().workspace = Some(Workspace {
        folder: format!("{A_FOLDER}/{}", "deep/".repeat(40)),
        branch: Some("a-branch-with-a-name-that-goes-on-and-on".to_owned()),
    });
    for width in [60, 100, 200] {
        assert_eq!(pressed(&trial, width, "×"), Some(Action::LeaveFolder));
        assert_eq!(
            pressed(&trial, width, "deep/"),
            Some(Action::Run(Command::Folder))
        );
    }
}
