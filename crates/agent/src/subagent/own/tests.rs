use common::{Abilities, Effort};

use super::*;
use crate::fake::TestFolder;

const REVIEWER: &str = "\
---
name: reviewer
description: Looks for mistakes in a change
tools: Read, Grep, Glob
model: opus
effort: xhigh
color: red
---
Look for bugs first.
";

fn setup(name: &str) -> (TestFolder, OwnAgents) {
    let test = TestFolder::new(name);
    let file = |path: &str, text: &str| test.write(path, text);
    file("app/.claude/agents/reviewer.md", REVIEWER);
    file(
        "app/.claude/agents/work/docs writer.md",
        "---\ndescription: Writes the docs\ndisallowedTools:\n  - Bash(rm:*)\nmodel: inherit\n---\n",
    );
    file(
        "app/.agents/agents/planner.md",
        "---\nname: Planner\ndescription: Thinks ahead\npermissionMode: plan\n---\nPlan it.",
    );
    file("app/.claude/agents/README.md", "# About these agents\n");
    file(
        "app/.agents/agents/qa_engineer.md",
        "# QA Engineer (QE)\n## Role\nChecks the work of the others.\n1. Run the tests\n",
    );
    file("app/.agents/agents/empty.md", "\n");
    file(
        "home/.claude/agents/mine.md",
        "---\nname: Reviewer\ndescription: Mine\n---\nMy own.",
    );
    file(
        "home/.agents/agents/web.md",
        "---\ndescription: Searches the web\ntools: [DrawPicture]\n---\nSearch.",
    );
    let boundary = Boundary::new(&test.path().join("app")).unwrap();
    let home = test.path().join("home");
    let agents = OwnAgents::find(Some(&boundary), Some(&home));
    (test, agents)
}

#[test]
fn agents_come_from_the_project_and_from_home() {
    let (_test, agents) = setup("own-found");
    let names: Vec<&str> = agents.iter().map(|agent| agent.name.as_str()).collect();
    assert_eq!(
        names,
        ["docs-writer", "Planner", "qa_engineer", "reviewer", "web"]
    );
    let plain = agents.named("qa_engineer").unwrap();
    assert_eq!(plain.description, "Checks the work of the others.");
    assert_eq!(plain.allowed, Allowed::everything());
    assert!(plain.instructions.starts_with("# QA Engineer"));
    let reviewer = agents.named("REVIEWER").unwrap();
    assert_eq!(reviewer.origin, Origin::Project);
    assert_eq!(reviewer.instructions, "Look for bugs first.");
    assert_eq!(reviewer.model.as_deref(), Some("opus"));
    assert_eq!(reviewer.effort, Some(Effort::XHigh));
    assert_eq!(agents.named("docs-writer").unwrap().model, None);
    assert_eq!(agents.named("docs-writer").unwrap().effort, None);
    assert!(agents.named("readme").is_none());
}

#[test]
fn a_file_says_what_its_agent_can_do() {
    let (_test, agents) = setup("own-tools");
    let can = |name: &str| agents.named(name).unwrap().allowed.abilities();
    let only_looks = Abilities {
        look: true,
        ..Abilities::default()
    };
    assert_eq!(can("reviewer"), only_looks);
    assert_eq!(can("planner"), only_looks);
    let writes = Abilities {
        change_files: true,
        use_servers: true,
        ..only_looks
    };
    assert_eq!(can("docs-writer"), writes);
    assert_eq!(can("web"), Abilities::default());
}

#[test]
fn only_agents_that_can_work_are_in_the_list() {
    let (_test, agents) = setup("own-listed");
    let catalog = agents.catalog(4000).unwrap();
    assert!(catalog.contains("- reviewer: Looks for mistakes"));
    assert!(!catalog.contains("web"));
    assert_eq!(OwnAgents::default().catalog(4000), None);
}
