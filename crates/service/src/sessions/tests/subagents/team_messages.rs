use std::thread::sleep;

use common::{Correspondent, Letter, SubagentState, WaitingId};
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::subagents::running::{cards, done_in, slowly};
use crate::sessions::tests::*;

const WRITE: &str = "Write it";
const TEST: &str = "Test it";

fn errand(title: &str, task: &str) -> (&'static str, Value) {
    let input = json!({ "kind": "general", "title": title, "task": task });
    ("spawn_agent", input)
}

fn task(words: &str) -> String {
    format!("\"content\":\"{words}")
}

fn tell(to: &str, text: &str) -> Reply {
    Reply::calls(&[], &[("tell_agent", json!({ "to": to, "text": text }))])
}

fn letter(from: Correspondent, to: Correspondent, text: &str) -> Letter {
    Letter {
        from,
        to,
        text: text.into(),
    }
}

fn agent(name: &str) -> Correspondent {
    Correspondent::Agent(name.into())
}

impl App {
    fn letters(&self, session: SessionId) -> Vec<Letter> {
        self.ask(ClientRequest::OpenSession(session));
        self.wait_for(|event| match event {
            ServerEvent::SessionOpened { team, .. } => Some(team.letters),
            _ => None,
        })
    }

    fn helpers(&self, lead: SessionId) -> Vec<(String, SessionId)> {
        let cards = cards(&self.messages(lead)).into_iter();
        cards.map(|card| (card.title, card.session)).collect()
    }

    fn waits_in(&self, session: SessionId) -> WaitingId {
        self.wait_for(|event| match event {
            ServerEvent::WaitingChanged {
                session: id,
                waiting,
            } if id == session => waiting.first().map(|waiting| waiting.id),
            _ => None,
        })
    }
}

impl Work {
    fn asked_about(&self, words: &str) -> Vec<String> {
        let requests = self.model.requests().into_iter();
        let bodies = requests.map(|asked| asked.body);
        bodies.filter(|body| body.contains(words)).collect()
    }

    fn until_asked_about(&self, words: &str, times: usize) {
        let end = Instant::now() + PATIENCE;
        while self.asked_about(words).len() < times {
            assert!(Instant::now() < end, "it was never asked");
            sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn words_for_an_agent_at_work_reach_it_and_stop_nothing() {
    let work = Work::new(
        "team-words",
        vec![
            Reply::calls(&[], &[errand(WRITE, "Write in ink")]),
            Reply::answer(&["It writes"]),
            Reply::answer(&["Ok"]),
        ],
    );
    let looks = Reply::calls(&["Look"; 40], &[("read_file", json!({ "path": "a.txt" }))]);
    let slow = looks.slowly(Duration::from_millis(8));
    work.model.reply_to(&task("Write in ink"), slow);
    work.model
        .reply_to(&task("Write in ink"), Reply::answer(&["Blue"]));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    work.app.messages(helper);
    work.app.say(helper, "Make it blue");
    let message = work.app.waits_in(helper);
    work.app.ask(ClientRequest::SendWaiting {
        session: helper,
        message,
    });
    work.is_now(work.session, Activity::Done);
    let asked = work.asked_about(&task("Write in ink"));
    assert_eq!((asked.len(), work.model.requests().len()), (2, 5));
    assert!(asked[1].contains("Make it blue") && asked[1].contains("LookLook"));
    let talk = work.app.messages(helper);
    assert_eq!(talk[2..], [user("Make it blue"), assistant("Blue")]);
    let sent = letter(Correspondent::User, agent(WRITE), "Make it blue");
    let answer = letter(agent(WRITE), Correspondent::User, "Blue");
    assert_eq!(work.app.letters(work.session), [sent, answer]);
    let main = work.app.messages(work.session);
    assert!(!format!("{main:?}").contains("Make it blue"));
    work.app.quit();
}

#[test]
fn the_user_talks_with_the_team_in_one_place() {
    let work = Work::new(
        "team-chat",
        vec![
            Reply::calls(
                &[],
                &[errand(WRITE, "Write in ink"), errand(TEST, "Test in ink")],
            ),
            Reply::answer(&["Ok"]),
            Reply::answer(&["Blue it is"]),
        ],
    );
    for (words, said) in [("Write in ink", "Blue"), ("Test in ink", "Seen")] {
        let looks = Reply::calls(&["Look"; 40], &[("read_file", json!({ "path": "a.txt" }))]);
        let slow = looks.slowly(Duration::from_millis(12));
        work.model.reply_to(&task(words), slow);
        work.model.reply_to(&task(words), Reply::answer(&[said]));
    }
    work.say(PermissionMode::AskBeforeEdits);
    work.until_asked_about(&task("Write in ink"), 1);
    work.until_asked_about(&task("Test in ink"), 1);
    let tell = |to: Option<SessionId>, text: &str| {
        work.app.ask(ClientRequest::TellTeam {
            session: work.session,
            to,
            text: text.into(),
            how: how(PermissionMode::AskBeforeEdits),
        });
    };
    tell(None, "Which colour?");
    work.is_now(work.session, Activity::Done);
    for words in ["Write in ink", "Test in ink"] {
        let asked = work.asked_about(&task(words));
        assert!(asked.len() == 2 && asked[1].contains("Which colour?"));
    }
    tell(None, "Take it");
    work.is_now(work.session, Activity::Done);
    let letters = work.app.letters(work.session);
    let asked = letter(
        Correspondent::User,
        Correspondent::Everyone,
        "Which colour?",
    );
    assert_eq!(letters[0], asked);
    for (who, said) in [(WRITE, "Blue"), (TEST, "Seen")] {
        assert!(letters[1..3].contains(&letter(agent(who), Correspondent::User, said)));
    }
    let last = letter(Correspondent::User, Correspondent::Main, "Take it");
    assert_eq!(letters[3..], [last]);
    let talk = work.app.messages(work.session);
    assert_eq!(
        talk[talk.len() - 2..],
        [user("Take it"), assistant("Blue it is")]
    );
    work.app.quit();
}

#[test]
fn an_agent_that_is_done_goes_on_and_only_it_is_asked() {
    let work = Work::new(
        "team-later",
        vec![
            Reply::calls(&[], &[errand(WRITE, "Write in ink")]),
            Reply::answer(&["It writes"]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.model
        .reply_to(&task("Write in ink"), Reply::answer(&["Written"]));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(work.session, Activity::Done);
    for (again, text) in ["Make it blue", "Make it red"].into_iter().enumerate() {
        let work = &work;
        work.model.reply_to(text, Reply::answer(&["Painted"]));
        work.app.say(helper, text);
        work.is_now(helper, Activity::Queued);
        work.is_now(helper, Activity::Idle);
        work.is_now(work.session, Activity::Done);
        assert_eq!(work.model.requests().len(), 5 + again);
    }
    let last = work.asked_about("Make it red").pop().unwrap();
    for known in ["Write in ink", "Written", "Make it blue", "Painted"] {
        assert!(last.contains(known), "{known}");
    }
    let messages = work.app.messages(work.session);
    assert_eq!(messages.len(), 2);
    let card = &cards(&messages)[0];
    assert_eq!((card.state, &card.doing), (SubagentState::Done, &None));

    let work = work.start_again();
    assert_eq!(work.app.letters(work.session).len(), 4);
    work.model.reply(Reply::answer(&["It is red"]));
    work.app.say(work.session, "Which color?");
    work.is_now(work.session, Activity::Done);
    let main = work.asked_about("Which color?").pop().unwrap();
    assert_eq!(main.matches("after the user wrote to it").count(), 2);
    let later = work.model.requests().len();
    work.model.reply(tell(WRITE, "Sign it"));
    work.model.reply(Reply::answer(&["It signs"]));
    work.model.reply(Reply::answer(&["Signed"]));
    let signed = Reply::answer(&["With a name"]);
    work.model
        .reply_to("message from the main agent", signed.clone());
    work.app.say(work.session, "Let it sign");
    work.is_now(work.session, Activity::Done);
    assert_eq!(work.model.requests().len(), later + 4);
    let talk = work.app.messages(helper);
    let sent = letter(Correspondent::Main, agent(WRITE), "Sign it");
    assert_eq!(talk.last().unwrap().1[0], Block::Letter(sent.clone()));
    assert_eq!(work.app.letters(work.session).last(), Some(&sent));
    work.app.quit();
}

#[test]
fn agents_of_two_chats_never_reach_each_other() {
    let work = Work::new("team-apart", Vec::new());
    let (first, app) = (work.session, &work.app);
    let second = app.new_project(work.folder.path().join("app"));
    let chats = [(first, "crimson"), (second, "indigo")];
    for (_, color) in chats {
        let (writes, tests) = (format!("Write in {color}"), format!("Test the {color}"));
        let team = [errand(WRITE, &writes), errand(TEST, &tests)];
        let begin = format!("Begin with {color}");
        let model = &work.model;
        model.reply_to(&task(&writes), done_in(60));
        model.reply_to(&task(&writes), done_in(0));
        let note = format!("The {color} one is wrong");
        model.reply_to(&task(&tests), tell(WRITE, &note));
        model.reply_to(&task(&tests), done_in(0));
        model.reply_to(&begin, Reply::calls(&[], &team));
        for _ in 0..3 {
            model.reply(Reply::answer(&["Ok"]));
        }
    }
    for (chat, color) in chats {
        app.say(chat, &format!("Begin with {color}"));
    }
    let mut over = Vec::new();
    app.wait_for(|event| {
        if let ServerEvent::ActivityChanged {
            session,
            activity: Activity::Done,
        } = event
        {
            over.push(session);
        }
        (over.len() == 2).then_some(())
    });
    for (chat, color) in chats {
        let note = format!("The {color} one is wrong");
        let sent = letter(agent(TEST), agent(WRITE), &note);
        assert_eq!(app.letters(chat), std::slice::from_ref(&sent));
        let helpers = app.helpers(chat);
        let titles: Vec<&str> = helpers.iter().map(|(title, _)| title.as_str()).collect();
        assert_eq!(titles, [WRITE, TEST]);
        let read = app.messages(helpers[0].1);
        let read = read.iter().flat_map(|(_, blocks)| blocks);
        let read: Vec<&Block> = read.filter(|b| matches!(b, Block::Letter(_))).collect();
        assert_eq!(read, [&Block::Letter(sent)]);
    }
    for body in work.model.requests().into_iter().map(|asked| asked.body) {
        assert!(!(body.contains("crimson") && body.contains("indigo")));
    }

    let model = &work.model;
    model.reply_to(
        "Only here",
        Reply::calls(&[], &[errand("Paint", "Paint now")]),
    );
    model.reply_to("Only here", Reply::answer(&["It paints"]));
    model.reply_to(&task("Paint now"), slowly());
    app.say(first, "Only here");
    work.until_asked_about(&task("Paint now"), 1);
    model.reply_to("Over there", tell("Paint", "Stop"));
    model.reply_to("Over there", Reply::answer(&["Nobody"]));
    app.say(second, "Over there");
    work.until_asked_about("Over there", 2);
    let refused = work.asked_about("Over there").pop().unwrap();
    assert!(refused.contains("There is no agent \\\"Paint\\\""));
    assert!(refused.contains("You can write to: Write it, Test it."));
    app.ask(ClientRequest::Interrupt(first));
    work.app.quit();
}

#[test]
fn a_stopped_agent_goes_on_only_when_the_user_says_so() {
    let work = Work::new(
        "team-stopped",
        vec![
            Reply::calls(&[], &[errand(WRITE, "Write in ink")]),
            Reply::answer(&["It writes"]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.model.reply_to(&task("Write in ink"), slowly());
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    work.app.messages(helper);
    work.app.say(helper, "Make it blue");
    let message = work.app.waits_in(helper);
    work.app.ask(ClientRequest::Interrupt(helper));
    work.is_now(work.session, Activity::Done);
    assert_eq!(work.asked_about(&task("Write in ink")).len(), 1);
    assert!(work.app.letters(work.session).is_empty());

    work.model
        .reply_to("Make it blue", Reply::answer(&["Blue"]));
    work.app.ask(ClientRequest::SendWaiting {
        session: helper,
        message,
    });
    work.is_now(work.session, Activity::Done);
    let card = &cards(&work.app.messages(work.session))[0];
    assert_eq!(card.state, SubagentState::Done);
    assert_eq!(work.app.messages(helper).last(), Some(&assistant("Blue")));
    work.app.quit();
}
