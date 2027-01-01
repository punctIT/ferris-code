use common::fake::TestFolder;

use super::*;

#[test]
fn it_begins_like_the_window_and_then_goes_its_own_way() {
    let data = TestFolder::new("terminal-settings");
    assert_eq!(Saved::read(data.path()), Saved::default());

    let window = "model = \"groq/fast\"\nthinking = false\neffort = \"high\"\n\
                  reduce_motion = true\n[agent_models]\nexplore = \"local/small\"\n";
    data.write("settings.toml", window);
    let mut saved = Saved::read(data.path());
    assert_eq!(saved.model, "groq/fast");
    assert!(!saved.thinking && saved.is_still);
    assert_eq!(saved.agents.explore.as_deref(), Some("local/small"));

    saved.model = "google/neon".into();
    saved.shows_details = false;
    saved.write(data.path()).unwrap();
    assert_eq!(Saved::read(data.path()), saved);
}

#[test]
fn never_asking_is_not_carried_into_the_next_start() {
    let data = TestFolder::new("terminal-full-auto");
    let saved = Saved {
        mode: PermissionMode::FullAuto,
        ..Saved::default()
    };
    saved.write(data.path()).unwrap();
    assert_eq!(Saved::read(data.path()).mode, PermissionMode::default());
}

#[test]
fn a_broken_file_is_not_the_end() {
    let data = TestFolder::new("terminal-broken");
    data.write("terminal.toml", "model = [");
    assert_eq!(Saved::read(data.path()), Saved::default());
}
