use common::{SubagentState, TeamTask, TeamTaskState};
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::subagents::running::{cards, slowly};
use crate::sessions::tests::*;

use TeamTaskState::{Done, Free, Taken, Waits};

fn share(input: Value) -> Reply {
    Reply::calls(&[], &[("share_tasks", input)])
}

fn told(task: &str) -> String {
    format!("and say why.]\\n{task}")
}

fn soon(words: &str) -> Reply {
    Reply::answer(&[words]).slowly(Duration::from_millis(30))
}

fn states(tasks: &[TeamTask]) -> Vec<TeamTaskState> {
    tasks.iter().map(|task| task.state).collect()
}

impl App {
    fn team_tasks(&self, session: SessionId) -> Vec<TeamTask> {
        self.ask(ClientRequest::OpenSession(session));
        self.wait_for(|event| match event {
            ServerEvent::SessionOpened { team, .. } => Some(team.tasks),
            _ => None,
        })
    }

    fn until_tasks_are(&self, wanted: &[TeamTaskState]) -> Vec<TeamTask> {
        let mut list = Vec::new();
        self.wait_for(|event| {
            if let ServerEvent::TeamTasksChanged { change, .. } = event {
                change.apply(&mut list);
            }
            (states(&list) == wanted).then(|| list.clone())
        })
    }
}

#[test]
fn a_shared_list_is_shown_and_kept() {
    let list = json!({ "agents": 2, "tasks": [
        "Page", "Style", { "task": "Check", "after": [1, 2] },
    ]});
    let replies = vec![share(list), Reply::answer(&["All done"])];
    let work = Work::new("share-kept", replies);
    work.model.reply_to(&told("Page"), soon("Made page.html"));
    work.model.reply_to(&told("Style"), soon("Made style.css"));
    work.model
        .reply_to(&told("Check"), Reply::answer(&["Fine"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.app.until_tasks_are(&[Taken, Taken, Waits]);
    work.is_now(work.session, Activity::Done);
    let whole = work.app.team_tasks(work.session);
    assert_eq!(states(&whole), [Done; 3]);
    assert_eq!(whole[2].result.as_deref(), Some("Fine"));
    let shown = cards(&work.app.messages(work.session));
    assert_eq!(shown.len(), 2);
    assert!(shown.iter().all(|card| card.state == SubagentState::Done));

    let work = work.start_again();
    assert_eq!(work.app.team_tasks(work.session), whole);
    work.app.quit();
}

#[test]
fn what_a_stop_leaves_on_the_list_can_go_on() {
    let list = json!({ "agents": 1, "tasks": ["Page", "Style"] });
    let work = Work::new("share-stop", vec![share(list)]);
    work.model.reply_to(&told("Page"), slowly());
    work.say(PermissionMode::AskBeforeEdits);
    work.app.until_tasks_are(&[Taken, Free]);
    let session = work.session;
    work.app.ask(ClientRequest::Interrupt(session));
    work.is_now(session, Activity::Idle);
    assert_eq!(states(&work.app.team_tasks(session)), [Free, Free]);

    work.model.reply(share(json!({ "agents": 1 })));
    work.model.reply(Reply::answer(&["Now it is done"]));
    work.model
        .reply_to(&told("Page"), Reply::answer(&["Made page.html"]));
    work.model
        .reply_to(&told("Style"), Reply::answer(&["Made style.css"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(session, Activity::Done);
    let requests = work.model.requests();
    let asked = requests.iter().map(|asked| &asked.body);
    let mut told_left =
        asked.filter(|body| body.contains("Not done: 1 \\\"Page\\\"; 2 \\\"Style\\\""));
    assert!(told_left.next().is_some());
    assert_eq!(states(&work.app.team_tasks(session)), [Done, Done]);
    work.app.quit();
}

#[test]
fn a_crash_leaves_no_task_taken() {
    let list = json!({ "agents": 1, "tasks": ["Page", "Style"] });
    let work = Work::new("share-crash", vec![share(list)]);
    work.model.reply_to(&told("Page"), slowly());
    work.say(PermissionMode::AskBeforeEdits);
    work.app.until_tasks_are(&[Taken, Free]);
    let work = work.start_again();
    assert_eq!(states(&work.app.team_tasks(work.session)), [Free, Free]);
    work.app.quit();
}

#[test]
fn the_agent_of_a_task_can_be_stopped_alone() {
    let list = json!({ "agents": 2, "tasks": ["Page", "Style"] });
    let replies = vec![share(list), Reply::answer(&["Ok"])];
    let work = Work::new("share-one-stops", replies);
    work.model.reply_to(&told("Page"), slowly());
    let words = ["It"; 30];
    let pause = Duration::from_millis(10);
    work.model
        .reply_to(&told("Style"), Reply::answer(&words).slowly(pause));
    work.model
        .reply_to(&told("Page"), Reply::answer(&["Made page.html"]));
    work.say(PermissionMode::AskBeforeEdits);
    let taken = work.app.until_tasks_are(&[Taken, Taken]);
    let who = taken[0].who.clone().unwrap();
    let shown = cards(&work.app.messages(work.session));
    let page = shown.iter().find(|card| card.title == who).unwrap();
    work.app.ask(ClientRequest::Interrupt(page.session));
    work.is_now(work.session, Activity::Done);
    let whole = work.app.team_tasks(work.session);
    assert_eq!(states(&whole), [Done, Done]);
    assert_ne!(whole[0].who, Some(who));
    work.app.quit();
}
