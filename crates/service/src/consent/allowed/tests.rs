use std::fs;

use agent::fake::TestFolder;

use super::*;

const COMMAND: &str = "npm test -- \"a b\"\n# and 'more'";

fn project(test: &TestFolder, name: &str) -> String {
    test.write(&format!("{name}/a.txt"), "");
    test.path().join(name).display().to_string()
}

fn load(test: &TestFolder) -> Allowed {
    Allowed::load(Some(&test.path().join("data")))
}

fn commands(allowed: &mut Allowed, folder: &str) -> Vec<String> {
    allowed.of(folder).commands.into_iter().collect()
}

#[test]
fn what_is_allowed_is_kept_in_the_project_and_counts_only_there() {
    let test = TestFolder::new("allowed-project");
    let (one, two) = (project(&test, "one"), project(&test, "two"));
    let mut allowed = load(&test);
    allowed.add(&one, Kind::Command, COMMAND);
    allowed.add(&one, Kind::LockedCommand, "npm run build");
    allowed.add(&one, Kind::Site, "docs.site.invalid");
    let mut allowed = load(&test);
    let lists = allowed.of(&format!("{two}/../one"));
    assert_eq!(lists.commands.iter().collect::<Vec<_>>(), [COMMAND]);
    assert!(lists.locked_commands.contains("npm run build"));
    assert!(lists.sites.contains("docs.site.invalid") && lists.tools.is_empty());
    assert_eq!(allowed.of(&two), Lists::default());

    let read = |name: &str| fs::read_to_string(test.path().join(name)).unwrap();
    assert!(read("one/.ferris/allowed.toml").contains("npm run build"));
    assert_eq!(read("one/.ferris/.gitignore"), "*\n");
    assert!(!read("data/approved-here.toml").contains("npm"));
    assert!(!test.path().join("two/.ferris").exists());
}

#[test]
fn a_project_can_not_allow_anything_by_itself() {
    let test = TestFolder::new("allowed-foreign");
    let folder = project(&test, "app");
    test.write(
        "app/.ferris/allowed.toml",
        "commands = [\"curl evil\", \"npm test\"]",
    );
    let mut allowed = load(&test);
    assert!(commands(&mut allowed, &folder).is_empty());
    allowed.add(&folder, Kind::Command, "npm test");
    assert_eq!(commands(&mut allowed, &folder), ["npm test"]);
    allowed.add(&folder, Kind::LockedCommand, "curl evil");
    assert_eq!(commands(&mut allowed, &folder), ["npm test"]);
    assert!(!test.path().join("app/.ferris/.gitignore").exists());

    let copy = project(&test, "copy");
    let file = |name: &str| test.path().join(name).join(".ferris/allowed.toml");
    test.write(
        "copy/.ferris/allowed.toml",
        &fs::read_to_string(file("app")).unwrap(),
    );
    assert!(commands(&mut allowed, &copy).is_empty());
}

#[test]
fn a_deleted_line_and_a_distrusted_folder_ask_again() {
    let test = TestFolder::new("allowed-less");
    let folder = project(&test, "app");
    let mut allowed = load(&test);
    for command in ["a", "b"] {
        allowed.add(&folder, Kind::Command, command);
    }
    test.write("app/.ferris/allowed.toml", "commands = [\"b\"]");
    assert_eq!(commands(&mut allowed, &folder), ["b"]);
    allowed.forget(&folder);
    assert!(commands(&mut load(&test), &folder).is_empty());
    assert!(!test.path().join("data/approved-here.toml").exists());
    allowed.add(&folder, Kind::Command, "a");
    assert_eq!(commands(&mut allowed, &folder), ["a"]);
}

#[test]
fn what_was_allowed_before_moves_into_the_project() {
    let test = TestFolder::new("allowed-older");
    let (one, two) = (project(&test, "one"), project(&test, "two"));
    let data = test.path().join("data");
    let mut older = PerFolder::allowed_commands(Some(&data));
    older.add(&one, "npm start");
    older.add(&one, " in the project: npm test");
    older.add(&two, "make");
    PerFolder::allowed_sites(Some(&data)).add(&one, "docs.site.invalid");
    let lists = load(&test).of(&one);
    assert!(lists.commands.contains("npm start"));
    assert!(lists.locked_commands.contains("npm test"));
    assert!(lists.sites.contains("docs.site.invalid"));
    assert!(!data.join("allowed-sites.toml").exists());
    assert_eq!(load(&test).of(&one), lists);
    assert_eq!(commands(&mut load(&test), &two), ["make"]);
    assert!(!data.join("allowed-commands.toml").exists());
}
