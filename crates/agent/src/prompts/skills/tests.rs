use crate::fake::TestFolder;
use crate::prompts::skills::*;

fn names(skills: &Skills) -> Vec<&str> {
    skills.0.iter().map(|skill| skill.name.as_str()).collect()
}

fn setup(name: &str) -> (TestFolder, Boundary) {
    let test = TestFolder::new(name);
    let file = |path: &str, text: &str| test.write(path, text);
    file(
        "app/.claude/skills/review/SKILL.md",
        "---\ndescription: Looks at a change\nargument-hint: \"[file]\"\n---\nLook at $0.",
    );
    file(
        "app/.agents/skills/release/SKILL.md",
        "# Release\n\nShips a version.\n",
    );
    file(
        "app/.agents/skills/secret-step/SKILL.md",
        "---\nname: background\nuser-invocable: false\ndescription: Only for the model\n---\nKnow this.",
    );
    file("app/.claude/commands/fix.md", "Fix the issue $ARGUMENTS.");
    file("app/.claude/commands/db/migrate.md", "Migrate.");
    file(
        "app/.claude/skills/empty/SKILL.md",
        "---\nname: empty\n---\n",
    );
    file(
        "home/.claude/skills/Review/SKILL.md",
        "---\ndisable-model-invocation: true\n---\nMy own review.",
    );
    let boundary = Boundary::new(&test.path().join("app")).unwrap();
    (test, boundary)
}

#[test]
fn skills_come_from_the_project_and_from_home() {
    let (test, boundary) = setup("skills-found");
    let project = Skills::find(Some(&boundary), None);
    let expected = [
        "background",
        "db:migrate",
        "fix",
        "release",
        "review",
        "studio",
    ];
    assert_eq!(names(&project), expected);
    assert_eq!(project.for_user().len(), 5);
    let review = project.called_by_user("Review").unwrap();
    assert_eq!(review.hint.as_deref(), Some("[file]"));
    assert_eq!(review.origin, Origin::Project);
    let release = project.called_by_model("/release").unwrap();
    assert_eq!(release.description, "Ships a version.");
    assert!(project.called_by_user("background").is_none());

    let home = test.path().join("home");
    let both = Skills::find(Some(&boundary), Some(&home));
    let mine = both.called_by_user("review").unwrap();
    assert_eq!(mine.origin, Origin::Personal);
    assert!(both.called_by_model("review").is_none());
    assert_eq!(names(&both).len(), 6);
}

#[test]
fn the_text_names_the_folder_of_the_skill() {
    let (_test, boundary) = setup("skills-text");
    let skills = Skills::find(Some(&boundary), None);
    let text = skills.called_by_user("review").unwrap();
    let text = text.text("src/main.rs", 1000);
    assert!(text.starts_with("Look at src/main.rs.\n\n[The other files"));
    assert!(!text.contains(r"\\?\"));
    let fix = skills.called_by_user("fix").unwrap().text("12", 1000);
    assert_eq!(fix, "Fix the issue 12.");
}

#[test]
fn the_catalog_fits_the_room_it_has() {
    let (_test, boundary) = setup("skills-catalog");
    let skills = Skills::find(Some(&boundary), None);
    let whole = skills.catalog(4000).unwrap();
    assert!(whole.starts_with("- background: Only for the model\n- db:migrate: Migrate."));
    let names_only = skills.catalog(60).unwrap();
    assert_eq!(
        names_only,
        "- background\n- db:migrate\n- fix\n- release\n- review\n- studio"
    );
    assert!(skills.catalog(20).unwrap().contains("left out"));
    assert_eq!(Skills::default().catalog(4000), None);
}

#[test]
fn a_message_starts_a_skill_and_opens_its_folder() {
    let (test, boundary) = setup("skills-start");
    test.write("home/.claude/skills/Review/notes.md", "More.");
    let home = test.path().join("home");
    let skills = Skills::find(Some(&boundary), Some(&home));
    let grants = Grants::default();
    let start = |text| skills.started_by(text, 1000, &grants);
    assert_eq!(start("/unknown thing"), None);
    assert_eq!(start("/background"), None);
    let notes = home.join(".claude/skills/Review/notes.md");
    let notes = boundary.locate(&notes.display().to_string()).unwrap();
    assert!(grants.concern(&notes, Reach::Read).is_some());
    let text = start("/review src/main.rs").unwrap();
    assert!(text.starts_with("/review src/main.rs\n\n[With this"));
    assert!(text.contains("My own review.\n\nARGUMENTS: src/main.rs"));
    assert_eq!(grants.concern(&notes, Reach::Read), None);
}

#[test]
fn the_studio_is_there_in_every_project_and_can_be_replaced() {
    let (test, boundary) = setup("skills-studio");
    let skills = Skills::find(Some(&boundary), None);
    let studio = skills.called_by_user("studio").unwrap();
    assert_eq!((studio.origin, &studio.file), (Origin::BuiltIn, &None));
    assert_eq!(skills.called_by_model("Studio"), Some(studio));
    let catalog = skills.catalog(600).unwrap();
    assert!(catalog.contains("- studio: Ferris Studio. Design the pages"));
    let grants = Grants::default();
    let started = skills.started_by("/studio a booking page", 8000, &grants);
    let started = started.unwrap();
    assert!(started.contains("What to design: a booking page"));
    assert!(started.contains("Say what works") && !started.contains("$ARGUMENTS"));
    assert!(Skills::find(None, None).for_user().is_empty());

    let own = "---\ndescription: Mine.\n---\nDraw it my way.";
    test.write("app/.agents/skills/studio/SKILL.md", own);
    let skills = Skills::find(Some(&boundary), None);
    let studio = skills.called_by_user("studio").unwrap();
    assert_eq!(studio.description, "Mine.");
}
