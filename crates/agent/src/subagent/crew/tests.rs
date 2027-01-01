use super::*;
use crate::fake::TestFolder;

fn crew(name: &str) -> (TestFolder, Crew) {
    let home = TestFolder::new(name);
    let agent = |file: &str, text: &str| home.write(&format!(".claude/agents/{file}"), text);
    agent(
        "reviewer.md",
        "---\ndescription: Reviews\ntools: Read, Edit\n---\nBe strict.\nAnd fair.",
    );
    agent("runner.md", "---\ndescription: Runs\ntools: Bash\n---\n");
    agent(
        "web.md",
        "---\ndescription: Surfs\ntools: DrawPicture\n---\n",
    );
    let workspace = Workspace {
        folder: "/work/app".into(),
        branch: Some("main".into()),
    };
    let own = OwnAgents::find(None, Some(home.path()));
    let crew = Crew::new(Some(&workspace), Some("Use tabs."), own);
    (home, crew)
}

#[test]
fn only_the_one_who_just_looks_does_without_the_rules() {
    let (_home, crew) = crew("crew-briefs");
    let brief = |name: &str| {
        let brief = crew.brief(&crew.member(name).unwrap(), 1000);
        brief.content().to_owned()
    };
    let [explore, general, own] = ["explore", "General", "reviewer"].map(brief);
    assert!(explore.contains("only look") && !explore.contains("Use tabs."));
    assert!(general.contains("Change only") && general.ends_with("Use tabs."));
    assert!(own.contains("Change only") && own.contains("Use tabs."));
    assert!(own.ends_with(
        "You are the agent reviewer. These are your own instructions:\n\nBe strict.\nAnd fair."
    ));
    for brief in [explore, general] {
        assert!(brief.contains("/work/app, on the git branch main."));
        assert!(brief.len() < 2050, "{} bytes", brief.len());
    }
    let short = crew.brief(&crew.member("reviewer").unwrap(), 12);
    assert!(
        short
            .content()
            .contains("Be strict.\n[The rest was left out")
    );
}

#[test]
fn plan_mode_leaves_only_the_ones_who_can_look() {
    let (_home, crew) = crew("crew-names");
    let names = ["explore", "general", "reviewer", "runner"];
    assert_eq!(crew.names(false), names);
    assert_eq!(crew.names(true), ["explore", "reviewer"]);
    let ready = |name: &str, only_plans| crew.member(name).unwrap().ready(only_plans);
    assert_eq!(ready("web", false), Err(NO_TOOLS));
    assert_eq!(ready("runner", true), Err(ONLY_EXPLORE));
    assert!(ready("reviewer", true).unwrap().allowed.only_looks());
    assert!(!ready("reviewer", false).unwrap().allowed.only_looks());
    assert_eq!(crew.member("somebody"), None);
    let again = |only_plans| crew.member("general").unwrap().again(only_plans).unwrap();
    assert!(again(true).allowed.only_looks() && !again(false).allowed.only_looks());
    let brief = |only_plans| crew.brief(&again(only_plans), 1000).content().to_owned();
    assert!(brief(true).contains("still planning") && !brief(false).contains("planning"));
}

#[test]
fn the_user_sees_all_of_them() {
    let (_home, crew) = crew("crew-shown");
    let shown = crew.for_user();
    let names: Vec<&str> = shown.iter().map(|agent| agent.kind.name()).collect();
    assert_eq!(names, ["explore", "general", "reviewer", "runner", "web"]);
    assert_eq!((shown[0].origin, &shown[0].file), (Origin::BuiltIn, &None));
    assert!(shown[0].can.look && !shown[0].can.change_files);
    assert!(shown[1].can.change_files && shown[1].can.run_commands);
    let file = shown[2].file.as_ref().unwrap();
    assert!(file.ends_with("reviewer.md") && !file.contains(r"\\?\"));
    assert!(!shown[4].can.anything());
}

#[test]
fn a_message_can_ask_for_agents() {
    let (_home, crew) = crew("crew-asked");
    let asked = |text: &str| crew.asked_for(text, false);
    let one = asked("Let @Reviewer look at src/a.rs, @reviewer!").unwrap();
    assert!(
        one.contains("asks for the agent reviewer. Send it with spawn_agent, kind \"reviewer\"")
    );
    let two = asked("@explore first, then @runner").unwrap();
    assert!(two.contains("these agents: explore, runner. Send each"));
    assert_eq!(asked("@somebody look at @src/reviewer"), None);
    assert_eq!(asked("ask the reviewer"), None);
}

#[test]
fn an_agent_of_the_user_can_take_the_place_of_ours() {
    let home = TestFolder::new("crew-explore");
    let text = "---\ndescription: Knows the way\n---\nLook in docs first.";
    home.write(".agents/agents/Explore.md", text);
    let crew = Crew::new(None, None, OwnAgents::find(None, Some(home.path())));
    assert_eq!(crew.names(false), ["general", "Explore"]);
    let explore = crew.member("explore").unwrap();
    assert_eq!(explore.kind, SubagentKind::Own("Explore".into()));
}
