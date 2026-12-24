use common::{Origin, Permission, PermissionMode, ToolOutput};

use crate::mcp::tests::pretended;
use crate::mcp::{Allowance, Definition, Logins, Servers, State, Wanted};
use crate::subagent::OwnAgents;
use crate::turn::tests::extensions::helping::{
    asked_of, asked_to, errand, leading_with, results, tools_in,
};
use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::*;

const ROOMY: Budget = Budget::of(60_000);
const TIGHT: Budget = Budget::of(1000);

struct Desk {
    bench: Bench,
    servers: Arc<Servers>,
    _runtime: Runtime,
}

fn wanted(name: &str, kind: &str, allowance: Allowance) -> Wanted {
    Wanted {
        definition: Definition {
            name: name.into(),
            origin: Origin::Project,
            place: pretended(kind),
        },
        allowance,
    }
}

impl Desk {
    fn new(name: &str, replies: &[AskReply], wanted: Vec<Wanted>) -> Self {
        let bench = Bench::new(name, replies);
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let provider = Provider::new().unwrap();
        let servers = Servers::new(
            None,
            &provider,
            Logins::default(),
            runtime.handle().clone(),
            || {},
        );
        servers.update(wanted);
        Self {
            bench,
            servers: Arc::new(servers),
            _runtime: runtime,
        }
    }

    fn play(&self, room: Budget, replies: Vec<Reply>) -> FakeModel {
        self.play_with(room, FakeModel::start(replies))
    }

    fn play_with(&self, room: Budget, model: FakeModel) -> FakeModel {
        let mut task = leading_with(&self.bench, &model, OwnAgents::default());
        task.model.budget = ROOMY;
        task.history
            .insert(0, ChatMessage::system("You write code."));
        let servers = self.servers.clone();
        task.tools = task
            .tools
            .map(|tools| tools.within(room).served_by(servers));
        play(&task, &self.bench.person).unwrap();
        model
    }

    fn cards(&self) -> Vec<(ToolKind, String, ToolStatus, Option<String>)> {
        let seen = self.bench.person.seen().into_iter();
        let done = seen.filter_map(|progress| match progress {
            Progress::ToolChanged(call) | Progress::ToolStarted(call) => match call.status {
                ToolStatus::Running | ToolStatus::Waiting => None,
                status => Some((call.kind, call.target, status, call.note)),
            },
            _ => None,
        });
        done.collect()
    }
}

fn add(text: &str) -> (&'static str, Value) {
    ("mcp__notes__add_note", json!({ "text": text }))
}

#[test]
fn a_server_starts_after_a_yes_and_its_tools_ask_too() {
    let yes = [AskReply::AllowOnce, AskReply::AllowAlways];
    let desk = Desk::new(
        "serving-asks",
        &yes,
        vec![wanted("notes", "modern", Allowance::Wanted)],
    );
    let model = desk.play(
        ROOMY,
        vec![
            Reply::calls(&[], &[add("milk")]),
            Reply::calls(&[], &[add("eggs")]),
            Reply::answer(&["Done"]),
        ],
    );
    let [start, tool]: [Permission; 2] = desk.bench.asked().try_into().unwrap();
    assert_eq!(start.concern, Concern::StartsServer);
    assert!(start.target.starts_with("notes\n") && start.target.contains("NOTE=here"));
    assert_eq!(tool.concern, Concern::UsesServer);
    assert_eq!(tool.target, "notes: add_note");
    assert_eq!(tool.preview, ToolOutput::Text(vec!["text: milk".into()]));
    let connect = desk.cards().remove(0);
    let tools = Some("5 tools".to_owned());
    assert_eq!(
        connect,
        (ToolKind::Connect, "notes".into(), ToolStatus::Passed, tools)
    );
    let said = results(&desk.bench.person);
    assert_eq!(
        said,
        [("Added: milk".into(), false), ("Added: eggs".into(), false)]
    );
    assert!(tools_in(&model, 0).contains(&"mcp__notes__find_note".into()));
    let system = body(&model, 0)["messages"][0]["content"].to_string();
    assert!(system.starts_with("\"You write code.") && system.contains("Say hello first."));

    desk.play(ROOMY, vec![Reply::answer(&["Again"])]);
    let connects = desk.cards().into_iter();
    let connects = connects.filter(|card| card.0 == ToolKind::Connect);
    assert_eq!(connects.count(), 1);
}

#[test]
fn a_no_is_kept_and_the_work_goes_on() {
    let desk = Desk::new(
        "serving-no",
        &[AskReply::Deny { why: None }],
        vec![wanted("notes", "modern", Allowance::Wanted)],
    );
    for _ in 0..2 {
        let model = desk.play(ROOMY, vec![Reply::answer(&["Fine"])]);
        assert!(!tools_in(&model, 0).iter().any(|name| name.contains("mcp")));
    }
    assert_eq!(desk.bench.asked().len(), 1);
    assert_eq!(desk.cards().len(), 1);
}

#[test]
fn a_server_that_fails_says_why_and_is_not_tried_again() {
    let desk = Desk::new(
        "serving-fails",
        &[],
        vec![wanted("notes", "broken", Allowance::Given)],
    );
    desk.play(ROOMY, vec![Reply::answer(&["Fine"])]);
    desk.play(ROOMY, vec![Reply::answer(&["Fine"])]);
    let cards = desk.cards();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].2, ToolStatus::Failed);
    let state = desk.servers.all()[0].state();
    assert!(matches!(state, State::Failed { .. }));
}

#[test]
fn plan_mode_keeps_only_what_looks() {
    let desk = Desk::new(
        "serving-plan",
        &[AskReply::AllowOnce],
        vec![wanted("notes", "legacy", Allowance::Given)],
    );
    desk.bench.kit.permissions.set_mode(PermissionMode::Plan);
    let look = ("mcp__notes__find_note", json!({ "text": "milk" }));
    let model = desk.play(
        ROOMY,
        vec![
            Reply::calls(&[], &[look, add("milk")]),
            Reply::answer(&["Done"]),
        ],
    );
    let names = tools_in(&model, 0);
    let served: Vec<_> = names.iter().filter(|name| name.contains("mcp")).collect();
    assert_eq!(served, ["mcp__notes__find_note"]);
    let said = results(&desk.bench.person);
    assert!(said[0].0.starts_with("Found: milk") && said[1].1);
    assert_eq!(desk.bench.asked().len(), 1);
}

#[test]
fn a_small_model_searches_for_tools() {
    let desk = Desk::new(
        "serving-search",
        &[AskReply::AllowOnce],
        vec![
            wanted("notes", "modern", Allowance::Given),
            wanted("more", "legacy", Allowance::Given),
        ],
    );
    let find = ("find_mcp_tools", json!({ "words": "write a note" }));
    let using = (
        "use_mcp_tool",
        json!({ "name": "mcp__more__add_note", "input": { "text": "a" } }),
    );
    let wrong = ("use_mcp_tool", json!({ "name": "read_file", "input": {} }));
    let model = desk.play(
        TIGHT,
        vec![
            Reply::calls(&[], &[find]),
            Reply::calls(&[], &[using, wrong]),
            Reply::answer(&["Done"]),
        ],
    );
    let names = tools_in(&model, 0);
    let served: Vec<_> = names.iter().filter(|name| name.contains("mcp")).collect();
    assert_eq!(served, ["find_mcp_tools", "use_mcp_tool"]);
    let said = results(&desk.bench.person);
    assert!(
        said[0]
            .0
            .contains("mcp__notes__add_note: Writes a new note")
    );
    assert_eq!(said[1], ("Added: a".into(), false));
    assert_eq!(said[2], ("There is no tool named read_file.".into(), true));
}

#[test]
fn only_an_agent_that_works_gets_the_servers() {
    let desk = Desk::new(
        "serving-agents",
        &[AskReply::AllowOnce],
        vec![wanted("notes", "modern", Allowance::Given)],
    );
    let both = [errand("explore", "Look"), errand("general", "Work")];
    let model = FakeModel::start(vec![Reply::calls(&[], &both), Reply::answer(&["Done"])]);
    model.reply_to(&asked_to("Look"), Reply::answer(&["Looked"]));
    model.reply_to(&asked_to("Work"), Reply::calls(&[], &[add("milk")]));
    model.reply_to(&asked_to("Work"), Reply::answer(&["Worked"]));
    let model = desk.play_with(ROOMY, model);
    let looked = asked_of(&model, "Look")[0];
    let worked = asked_of(&model, "Work")[0];
    let has = |request| {
        tools_in(&model, request)
            .iter()
            .any(|name| name.contains("mcp"))
    };
    assert!(has(0) && !has(looked) && has(worked));
    let looks = body(&model, looked)["messages"].to_string();
    let works = body(&model, worked)["messages"].to_string();
    assert!(!looks.contains("Say hello") && works.contains("Say hello"));
    let said = results(&desk.bench.person);
    let worked = ("Worked".to_owned(), false);
    assert!(said.contains(&worked), "{said:?}");
    assert_eq!(desk.bench.asked().len(), 1);
}
