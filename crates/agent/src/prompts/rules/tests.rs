use crate::fake::TestFolder;
use crate::prompts::rules::*;

fn project(test: &TestFolder) -> Boundary {
    Boundary::new(&test.path().join("app")).unwrap()
}

fn read(test: &TestFolder) -> String {
    let rules = Rules::find(Some(&project(test)), None, 8000);
    rules.text().unwrap_or_default()
}

#[test]
fn the_first_main_file_counts() {
    let test = TestFolder::new("rules-main");
    test.write("app/src/main.rs", "");
    assert_eq!(read(&test), "");
    test.write("app/.claude/CLAUDE.md", "Use tabs.");
    assert!(read(&test).contains(".claude/CLAUDE.md. Follow them:\n\nUse tabs."));
    test.write("app/AGENTS.md", "Use spaces.\n");
    test.write("app/CLAUDE.local.md", "I like short answers.");
    let text = read(&test);
    assert!(text.contains("in AGENTS.md. Follow them:\n\nUse spaces."));
    assert!(!text.contains("Use tabs."));
    assert!(text.ends_with("I like short answers."));
}

#[test]
fn rules_for_some_files_are_only_named() {
    let test = TestFolder::new("rules-folder");
    test.write("app/.claude/rules/style.md", "Short functions.");
    let api = "---\npaths:\n  - src/api/**\n  - \"*.proto\"\n---\nNever break the API.";
    test.write("app/.claude/rules/back/api.md", api);
    let text = read(&test);
    assert!(text.contains("Short functions."));
    assert!(text.ends_with("- src/api/**, *.proto: .claude/rules/back/api.md"));
    assert!(!text.contains("Never break the API."));
}

#[test]
fn imported_files_come_in_but_nothing_from_outside() {
    let test = TestFolder::new("rules-imports");
    test.write(
        "app/AGENTS.md",
        "See @docs/style.md, and ask @teo.\n<!-- a note\nfor people -->\n`@docs/code.md`\n```\n@docs/code.md\n```\n@../notes.md @.env\nEnd.",
    );
    test.write("app/docs/style.md", "Style: @more.md");
    test.write("app/docs/more.md", "More of it. @../AGENTS.md");
    test.write("app/docs/code.md", "NOT THIS");
    test.write("app/.env", "NOT THIS");
    test.write("notes.md", "NOT THIS");
    let text = read(&test);
    assert!(text.contains("ask @teo.\n\nStyle: @more.md\n\nMore of it."));
    assert!(text.ends_with("End."));
    assert!(!text.contains("NOT THIS") && !text.contains("for people"));
    assert_eq!(text.matches("See @docs/style.md").count(), 1);
}

#[test]
fn personal_rules_use_the_room_that_is_left() {
    let test = TestFolder::new("rules-personal");
    test.write("home/.claude/CLAUDE.md", &"Be brief.\n".repeat(400));
    test.write("app/AGENTS.md", "Use tabs.");
    let home = test.path().join("home");
    let rules = Rules::find(Some(&project(&test)), Some(&home), 8000);
    let text = rules.text().unwrap();
    assert!(text.starts_with("The user's own rules"));
    assert!(text.ends_with("Use tabs."));
    assert!(text.len() < 2500 && text.contains("left out"));
    let alone = Rules::find(None, Some(&home), 8000);
    assert!(alone.text().unwrap().contains("Be brief."));
}
