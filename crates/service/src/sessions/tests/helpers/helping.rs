use std::fs;

use common::{MessageId, ModelInfo, SessionSummary, Subagent, SubagentKind, SubagentState};
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::{Work, write};
use crate::sessions::tests::*;

fn errand(kind: &str, title: &str) -> (&'static str, Value) {
    let input = json!({ "kind": kind, "title": title, "task": format!("{title}, please") });
    ("spawn_agent", input)
}

fn send(errands: &[(&'static str, Value)]) -> Reply {
    Reply::calls(&[], errands)
}

fn asked_to(title: &str) -> String {
    format!("\"content\":\"{title}, please\"")
}

pub(in crate::sessions::tests) fn done_in(pause: u64) -> Reply {
    Reply::answer(&["Seen ", "all ", "of it"]).slowly(Duration::from_millis(pause))
}

pub(in crate::sessions::tests) fn slowly() -> Reply {
    Reply::answer(&["word "; 400]).slowly(Duration::from_millis(10))
}

pub(in crate::sessions::tests) fn cards(messages: &[(Role, Vec<Block>)]) -> Vec<Subagent> {
    let blocks = messages.iter().flat_map(|(_, blocks)| blocks);
    let cards = blocks.filter_map(|block| match block {
        Block::Agent(agent) => Some(agent.clone()),
        _ => None,
    });
    cards.collect()
}

impl Work {
    pub(in crate::sessions::tests) fn helper(&self) -> SessionSummary {
        self.app.wait_for(|event| match event {
            ServerEvent::Sessions(list) => list.into_iter().find(|s| s.parent.is_some()),
            _ => None,
        })
    }

    pub(in crate::sessions::tests) fn is_now(&self, session: SessionId, wanted: Activity) {
        self.app.wait_for(|event| match event {
            ServerEvent::ActivityChanged {
                session: id,
                activity,
            } => (id == session && activity == wanted).then_some(()),
            _ => None,
        });
    }

    pub(in crate::sessions::tests) fn connect_elsewhere(&self, model: &FakeModel, enabled: bool) {
        self.app.ask(ClientRequest::UpdateProvider(ProviderUpdate {
            kind: ProviderKind::AtomicChat,
            enabled,
            api_key: None,
            base_url: model.url(),
        }));
        self.app.wait_for(|event| match event {
            ServerEvent::Models { models, .. } => {
                let known = |m: &ModelInfo| m.provider == ProviderKind::AtomicChat && m.available;
                (models.iter().any(known) == enabled).then_some(())
            }
            _ => None,
        });
    }

    pub(in crate::sessions::tests) fn files(&self) -> usize {
        fs::read_dir(self.folder.path().join("data/sessions"))
            .unwrap()
            .count()
    }

    fn requests_of(&self, session: SessionId) -> u32 {
        self.app.ask(ClientRequest::OpenSession(session));
        self.app.wait_for(|event| match event {
            ServerEvent::SessionOpened { details, .. } => {
                Some(details.spent.iter().map(|on| on.spent.requests).sum())
            }
            _ => None,
        })
    }
}

#[test]
fn an_agent_has_its_own_conversation_even_after_a_restart() {
    let work = Work::new(
        "helper-talk",
        vec![
            send(&[errand("explore", "Read the file")]),
            Reply::answer(&["It reads"]),
            Reply::answer(&["One"]),
        ],
    );
    let its = asked_to("Read the file");
    work.model.reply_to(&its, read("a.txt"));
    work.model.reply_to(&its, Reply::answer(&["It says one"]));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper();
    assert_eq!(helper.parent, Some(work.session));
    assert_eq!(helper.title, "Read the file");
    work.is_now(work.session, Activity::Done);

    let work = work.start_again();
    let messages = work.app.messages(work.session);
    let [card] = &cards(&messages)[..] else {
        panic!("one card");
    };
    assert_eq!(
        (card.session, card.kind.clone()),
        (helper.id, SubagentKind::Explore)
    );
    assert_eq!((card.state, card.steps), (SubagentState::Done, 1));
    assert_eq!(card.doing, None);
    let talk = work.app.messages(helper.id);
    assert_eq!(talk[0], user("Read the file, please"));
    assert_eq!(tools(&talk), [("a.txt".into(), ToolStatus::Passed)]);
    assert_eq!(talk[1].1.last(), Some(&Block::Text("It says one".into())));
    let requests = (work.requests_of(work.session), work.requests_of(helper.id));
    assert_eq!(requests, (5, 2));

    let now = "And now?";
    work.model.reply_to(now, Reply::answer(&["Still one"]));
    work.app.say(helper.id, now);
    work.is_now(work.session, Activity::Done);
    let talk = work.app.messages(helper.id);
    assert_eq!(talk[2..], [user(now), assistant("Still one")]);
    assert_eq!(work.model.requests().len(), 6);
    work.app.quit();
}

#[test]
fn an_agent_can_use_the_model_of_another_provider() {
    let work = Work::new(
        "helper-elsewhere",
        vec![
            send(&[errand("explore", "Look here")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["One"]),
            send(&[errand("explore", "Look again")]),
            Reply::answer(&["It is away"]),
        ],
    );
    let elsewhere = FakeModel::start(vec![Reply::answer(&["It says one"])]);
    elsewhere.offer(&["org/qwen-9.gguf"]);
    let say = || {
        let mut how = how(PermissionMode::AskBeforeEdits);
        how.agents.explore = Some("atomic-chat/org/qwen-9.gguf".into());
        work.app.ask(ClientRequest::SendPrompt {
            session: work.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        work.is_now(work.session, Activity::Done);
    };
    work.connect_elsewhere(&elsewhere, true);
    say();
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards[0].state, SubagentState::Done);
    assert_eq!(cards[0].model.as_deref(), Some("qwen-9"));
    let asked = elsewhere.requests().into_iter();
    let asked: Vec<_> = asked.filter(|asked| !asked.body.is_empty()).collect();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].body.contains("org/qwen-9.gguf"));
    assert!(!format!("{asked:?}").contains("gsk_"));
    assert_eq!(work.model.requests().len(), 3);
    let spent = work.details().spent;
    let spent = spent.iter().map(|on| (on.provider, on.spent.requests));
    let spent: Vec<_> = spent.collect();
    assert_eq!(
        spent,
        [(ProviderKind::Groq, 3), (ProviderKind::AtomicChat, 1)]
    );

    work.connect_elsewhere(&elsewhere, false);
    say();
    let last = &work.model.requests()[4].body;
    assert!(last.contains("can't be used right now"));
    work.app.quit();
}

#[test]
fn the_user_can_ask_for_an_agent_with_another_model() {
    let on = |model: &str| {
        let (name, mut input) = errand("explore", "Look");
        input["model"] = json!(model);
        (name, input)
    };
    let work = Work::new(
        "helper-asked-model",
        vec![
            send(&[on("Atomic Chat"), on("gemini"), errand("explore", "Look")]),
            Reply::answer(&["Here"]),
            Reply::answer(&["Ok"]),
        ],
    );
    let elsewhere = FakeModel::start(vec![Reply::answer(&["There"])]);
    elsewhere.offer(&["qwen-9"]);
    work.connect_elsewhere(&elsewhere, true);
    work.app.ask(ClientRequest::SendPrompt {
        session: work.session,
        text: "Send one with the local model".into(),
        pictures: Vec::new(),
        how: how(PermissionMode::AskBeforeEdits),
    });
    work.is_now(work.session, Activity::Done);
    let cards = cards(&work.app.messages(work.session));
    let models: Vec<_> = cards.iter().map(|card| card.model.as_deref()).collect();
    assert_eq!(models, [Some("qwen-9"), None]);
    assert!(cards.iter().all(|card| card.state == SubagentState::Done));
    let requests = work.model.requests();
    assert!(
        requests[0]
            .body
            .contains("groq: fake-1; atomic chat: qwen-9")
    );
    let last = &requests.last().unwrap().body;
    assert!(last.contains("No model that can work as an agent fits") && last.contains("There"));
    work.app.quit();
}

#[test]
fn an_agent_from_a_file_can_be_asked_for_by_its_name() {
    let work = Work::new(
        "helper-own",
        vec![
            send(&[errand("reviewer", "Review the file")]),
            Reply::answer(&["It reviews"]),
            Reply::answer(&["Fine"]),
        ],
    );
    let its = asked_to("Review the file");
    work.model.reply_to(&its, Reply::answer(&["It is short"]));
    work.folder.write(
        "app/.claude/agents/reviewer.md",
        "---\ndescription: Reviews files\ntools: Read\nmodel: haiku\n---\nBe strict.",
    );
    let folder = work.folder.path().join("app").display().to_string();
    work.app.ask(ClientRequest::ReadPrompts(Some(folder)));
    let known = work.app.wait_for(|event| match event {
        ServerEvent::PromptsRead { prompts, .. } => Some(prompts.agents),
        _ => None,
    });
    let names: Vec<&str> = known.iter().map(|agent| agent.kind.name()).collect();
    assert_eq!(names, ["explore", "general", "reviewer"]);
    assert_eq!(known[2].model.as_deref(), Some("haiku"));

    work.app.say(work.session, "Ask @reviewer about a.txt");
    work.is_now(work.session, Activity::Done);
    let messages = work.app.messages(work.session);
    assert_eq!(messages[0], user("Ask @reviewer about a.txt"));
    let cards = cards(&messages);
    assert_eq!(cards[0].kind, SubagentKind::Own("reviewer".into()));
    assert_eq!(
        (cards[0].state, &cards[0].model),
        (SubagentState::Done, &None)
    );
    let requests = work.model.requests();
    assert!(requests[0].body.contains("- reviewer: Reviews files"));
    assert!(requests[0].body.contains("asks for the agent reviewer"));
    let its = requests.iter().find(|asked| asked.body.contains(&its));
    let its = &its.unwrap().body;
    assert!(its.contains("Be strict.") && !its.contains("edit_file"));
    work.app.quit();
}

#[test]
fn a_file_can_name_the_model_of_its_agent() {
    let work = Work::new(
        "helper-own-model",
        vec![
            send(&[errand("scout", "Look")]),
            Reply::answer(&["It is away"]),
            send(&[errand("scout", "Look again")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.model.reply_to(&asked_to("Look again"), done_in(0));
    work.folder.write(
        "app/.agents/agents/scout.md",
        "---\ndescription: Looks around\nmodel: qwen-9\n---\n",
    );
    let say = |chosen: Option<&str>| {
        let mut how = how(PermissionMode::AskBeforeEdits);
        let kind = SubagentKind::Own("scout".into());
        how.agents.set(kind, chosen.map(str::to_owned));
        work.app.ask(ClientRequest::SendPrompt {
            session: work.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        work.is_now(work.session, Activity::Done);
    };
    say(None);
    let requests = work.model.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests[1].body.contains("asks for the model qwen-9"));
    let own = MODEL.to_owned();
    say(Some(&own));
    assert_eq!(work.model.requests().len(), 6);
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards.last().unwrap().state, SubagentState::Done);
    work.app.quit();
}

#[test]
fn a_question_of_an_agent_can_be_answered_from_both_conversations() {
    for from_the_agent in [false, true] {
        let work = Work::new(
            if from_the_agent {
                "helper-asks-there"
            } else {
                "helper-asks-here"
            },
            vec![
                send(&[errand("general", "Write it")]),
                Reply::answer(&["It writes"]),
                Reply::answer(&["Done"]),
            ],
        );
        let its = asked_to("Write it");
        work.model.reply_to(&its, write("b.txt", "b\n"));
        work.model.reply_to(&its, Reply::answer(&["Written"]));
        work.say(PermissionMode::AskBeforeEdits);
        let helper = work.helper().id;
        let ask = work.app.wait_for_ask();
        let from = ask.from.as_ref().unwrap();
        assert_eq!((from.session, from.title.as_str()), (helper, "Write it"));
        work.is_now(work.session, Activity::NeedsInput);
        for session in [work.session, helper] {
            work.app.ask(ClientRequest::OpenSession(session));
            let asks = work.app.wait_for(|event| match event {
                ServerEvent::SessionOpened { asks, .. } => Some(asks),
                _ => None,
            });
            assert_eq!(asks, std::slice::from_ref(&ask));
        }
        work.app.ask(ClientRequest::Reply {
            session: if from_the_agent { helper } else { work.session },
            ask: ask.id,
            reply: AskReply::AllowOnce,
        });
        let mut closed = Vec::new();
        work.app.wait_for(|event| {
            if let ServerEvent::AskClosed { session, .. } = event {
                closed.push(session);
            }
            (closed.len() == 2).then_some(())
        });
        assert_eq!(closed, [work.session, helper]);
        work.is_now(work.session, Activity::Done);
        assert_eq!(work.text("b.txt").as_deref(), Some("b\n"));
        assert_eq!(work.details().changed_by[0].message, MessageId(1));
        work.undo(MessageId(1));
        assert_eq!(work.text("b.txt"), None);
        work.app.quit();
    }
}

#[test]
fn stopping_the_answer_stops_its_agents() {
    let work = Work::new(
        "helper-stop-all",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            slowly(),
            slowly(),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    let mut working = 0;
    work.app.wait_for(|event| {
        if let ServerEvent::ActivityChanged {
            session,
            activity: Activity::Working,
        } = event
        {
            working += usize::from(session != work.session);
        }
        (working == 2).then_some(())
    });
    work.app.ask(ClientRequest::Interrupt(work.session));
    work.is_now(work.session, Activity::Idle);
    let states = cards(&work.app.messages(work.session));
    let states: Vec<SubagentState> = states.iter().map(|card| card.state).collect();
    assert_eq!(states, [SubagentState::Stopped; 2]);
    let end = Instant::now() + PATIENCE;
    while work.model.hung_up() < 2 {
        assert!(Instant::now() < end, "an agent still listens");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(work.model.requests().len(), 3);

    work.model.reply(Reply::answer(&["Again"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(work.session, Activity::Done);
    let body = &work.model.requests()[3].body;
    assert_eq!(body.matches("stopped this before it finished").count(), 2);
    work.app.quit();
}

#[test]
fn one_agent_can_be_stopped_alone() {
    let work = Work::new(
        "helper-stop-one",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            Reply::answer(&["One of them"]),
        ],
    );
    work.model.reply_to(&asked_to("Look here"), slowly());
    work.model.reply_to(&asked_to("Look there"), done_in(100));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    work.app.ask(ClientRequest::Interrupt(helper));
    work.is_now(work.session, Activity::Done);
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards[0].state, SubagentState::Stopped);
    assert_eq!(cards[1].state, SubagentState::Done);
    let last = &work.model.requests()[3].body;
    assert!(last.contains("The user stopped this agent"));
    work.app.quit();
}

#[test]
fn the_wait_for_the_limit_is_shown_in_the_main_conversation() {
    let work = Work::new(
        "helper-limit",
        vec![
            send(&[errand("explore", "Look")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["Ok"]),
        ],
    );
    let full = Reply::status(429, "{}").header("retry-after: 1");
    work.model.reply_to(&asked_to("Look"), full);
    work.model.reply_to(&asked_to("Look"), done_in(0));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    let mut waited = Vec::new();
    work.app.wait_for(|event| match event {
        ServerEvent::ActivityChanged {
            session,
            activity: Activity::LimitReached { .. },
        } => {
            waited.push(session);
            (waited.len() == 2).then_some(())
        }
        _ => None,
    });
    assert_eq!(waited, [helper, work.session]);
    work.is_now(work.session, Activity::Done);
    work.app.quit();
}

#[test]
fn agents_are_deleted_together_with_their_session() {
    let work = Work::new(
        "helper-delete",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            slowly(),
            slowly(),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    assert_eq!(work.files(), 3);
    work.app.ask(ClientRequest::DeleteSession(work.session));
    let mut deleted = Vec::new();
    work.app.wait_for(|event| {
        if let ServerEvent::SessionDeleted(id) = event {
            deleted.push(id);
        }
        deleted.contains(&work.session).then_some(())
    });
    assert_eq!(deleted.len(), 3);
    assert_eq!(work.files(), 0);
    work.app.quit();
}

#[test]
fn a_second_agent_joins_the_first_after_send_now() {
    let work = Work::new(
        "helper-joins",
        vec![
            send(&[errand("general", "Do X"), errand("explore", "Look")]),
            send(&[errand("general", "Do Y")]),
            Reply::answer(&["All three are done"]),
        ],
    );
    work.model.reply_to(&asked_to("Do X"), done_in(250));
    work.model.reply_to(&asked_to("Look"), done_in(0));
    work.model.reply_to(&asked_to("Do Y"), done_in(50));
    work.say(PermissionMode::AskBeforeEdits);
    let first = work.helper().id;
    work.is_now(first, Activity::Working);
    let session = work.session;
    work.app.say(session, "Start another one that does Y");
    let message = work.app.wait_for(|event| match event {
        ServerEvent::WaitingChanged { waiting, .. } => waiting.first().map(|w| w.id),
        _ => None,
    });
    work.app
        .ask(ClientRequest::SendWaiting { session, message });
    let mut over = Vec::new();
    work.app.wait_for(|event| {
        if let ServerEvent::BlockUpdated {
            block: Block::Agent(agent),
            ..
        } = &event
            && agent.state.is_over()
            && agent.title != "Look"
        {
            over.push((agent.title.clone(), agent.state));
        }
        let done = ServerEvent::ActivityChanged {
            session,
            activity: Activity::Done,
        };
        (event == done).then_some(())
    });
    let titles: Vec<&str> = over.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(titles, ["Do Y", "Do X"]);
    assert!(over.iter().all(|(_, how)| *how == SubagentState::Done));

    let work = work.start_again();
    let messages = work.app.messages(session);
    let roles: Vec<Role> = messages.iter().map(|(role, _)| *role).collect();
    let both = [Role::User, Role::Assistant];
    assert_eq!(roles, [both, both].concat());
    assert_eq!(cards(&messages[..2]).len(), 2);
    let cards = cards(&messages);
    let states: Vec<_> = cards.iter().map(|c| (c.title.as_str(), c.state)).collect();
    let done = SubagentState::Done;
    assert_eq!(states, [("Do X", done), ("Look", done), ("Do Y", done)]);
    assert_eq!(work.model.requests().len(), 6);
    work.app.quit();
}

#[test]
fn a_stop_is_remembered_when_agents_were_away() {
    let work = Work::new(
        "helper-stop-away",
        vec![
            send(&[errand("explore", "Look")]),
            Reply::answer(&["It looks"]),
        ],
    );
    work.model.reply_to(&asked_to("Look"), slowly());
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    while work.model.requests().len() < 3 {
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(150));
    let work = work.start_again();
    work.model.reply(Reply::answer(&["Again"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(work.session, Activity::Done);
    let messages = work.app.messages(work.session);
    assert_eq!(cards(&messages)[0].state, SubagentState::Stopped);
    let requests = work.model.requests();
    let last = &requests.last().unwrap().body;
    assert_eq!(last.matches("They won't report").count(), 1);
    work.app.quit();
}
