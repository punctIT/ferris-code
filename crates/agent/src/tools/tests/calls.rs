use crate::tools::tests::*;

#[test]
fn a_wrong_call_is_explained() {
    let why = |name, arguments| Action::read(&call(name, arguments)).unwrap_err();
    assert_eq!(why("rm", "{}"), "There is no tool named rm.");
    assert!(why("read_file", "{\"path\":").contains("JSON object"));
    assert!(why("read_file", "{}").contains("missing field `path`"));
    assert!(why("ask_user", r#"{"question":" "}"#).contains("question"));
    assert!(why("update_tasks", r#"{"tasks":[]}"#).contains("no steps"));
}

#[test]
fn missing_choices_may_be_null() {
    let search = r#"{"pattern":"fn main","path":null,"files":null}"#;
    let Ok(Action::Look(look)) = Action::read(&call("search", search)) else {
        panic!("it is a search");
    };
    assert_eq!((look.kind(), look.path()), (ToolKind::Search, ""));
    assert_eq!(look.target("."), "fn main");
    assert_eq!(look.target("src"), "fn main in src");
}

#[test]
fn the_tools_leave_room_for_the_talk() {
    let boundary = Boundary::new(&std::env::temp_dir()).unwrap();
    let kit = Kit::default();
    kit.permissions.in_sandbox.set(true);
    let toolbox = Toolbox::new(boundary, Arc::default(), kit, 1);
    let engine = Engine::new(SearchEngine::Exa, None);
    let toolbox = toolbox.leading(Crew::default()).searching_with(engine);
    let size = |toolbox: &Toolbox| -> usize {
        let specs = toolbox.specs().into_iter();
        specs
            .map(|t| t.name.len() + t.description.len() + t.parameters.to_string().len())
            .sum()
    };
    let whole = size(&toolbox);
    let toolbox = toolbox.within(Budget::of(8000));
    let tight = size(&toolbox);
    assert!(whole < 5600 && tight < 4900, "{whole}, {tight} bytes");
    let names = || {
        let specs = toolbox.specs().into_iter();
        specs.map(|t| t.name.into_owned()).collect::<Vec<_>>()
    };
    assert!(!names().contains(&"use_page".to_owned()));
    assert!(!names().contains(&"tell_agent".to_owned()));
    assert!(!names().contains(&"share_tasks".to_owned()));
    toolbox.mail().post().join("Test it", true, false);
    assert!(names().contains(&"tell_agent".to_owned()));
    assert!(names().contains(&"share_tasks".to_owned()));
    let address = Address::read("http://localhost:3000/").unwrap();
    toolbox.kit.panel.saw(&address, &[]);
    assert!(names().contains(&"use_page".to_owned()));
    assert_eq!(most_bytes(8000), 4000);
    assert_eq!(most_bytes(200_000), 32_000);
}

#[test]
fn plan_mode_has_only_tools_that_look() {
    let p = project("tools-plan");
    let toolbox = Toolbox::new(p.boundary.clone(), Arc::default(), p.kit.clone(), 1);
    let toolbox = toolbox.leading(Crew::default());
    let names = || -> Vec<String> {
        let specs = toolbox.specs();
        specs.iter().map(|s| s.name.to_string()).collect()
    };
    let looking = [
        "list_files",
        "search",
        "read_file",
        "read_web_page",
        "show_page",
        "see_page",
        "update_tasks",
        "ask_user",
    ];
    assert_eq!(names()[..8], looking);
    let changing = [
        "use_page",
        "edit_file",
        "write_file",
        "run_command",
        "check_command",
    ];
    assert_eq!(names()[8..13], changing);
    assert_eq!(names()[13..], ["spawn_agent"]);
    toolbox.mail().expect_a_team();
    assert_eq!(names()[13..], ["spawn_agent", "share_tasks", "tell_agent"]);
    p.kit.permissions.set_mode(common::PermissionMode::Plan);
    assert_eq!(names()[..8], looking);
    assert_eq!(names()[8..], ["propose_plan", "spawn_agent", "tell_agent"]);
    let kinds = toolbox.specs()[9].parameters["properties"]["kind"]["enum"].clone();
    assert_eq!(kinds, json!(["explore"]));
}
