use std::fs;
use std::path::Path;

use common::{MessageId, Wanted};

use crate::sessions::session::archive::{Archive, Record};
use crate::sessions::tests::*;

fn change_on_disk(folder: &Path, session: SessionId, from: &str, to: &str) {
    let path = folder.join("sessions").join(format!("{}.jsonl", session.0));
    let kept = fs::read_to_string(&path).unwrap();
    assert!(kept.contains(from), "{kept}");
    fs::write(path, kept.replace(from, to)).unwrap();
}

impl App {
    fn open_others(&self, count: usize) {
        for _ in 0..count {
            self.messages(self.new_session());
        }
    }
}

#[test]
fn only_the_last_opened_conversations_stay_in_memory() {
    let folder = TestFolder::new("let-go");
    let replies = vec![Reply::answer(&["All good"]), Reply::answer(&["Still so"])];
    let model = FakeModel::start(replies);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let first = app.new_session();
    app.messages(first);
    app.say(first, "How is it?");
    app.wait_until(Activity::Done);
    change_on_disk(folder.path(), first, "All good", "All fine");
    let shown = [user("How is it?"), assistant("All good")];
    for others in [0, 5, 9] {
        app.open_others(others);
        assert_eq!(app.messages(first), shown);
    }

    app.open_others(10);
    let shown = [user("How is it?"), assistant("All fine")];
    assert_eq!(app.messages(first), shown);

    app.open_others(10);
    app.say(first, "And now?");
    app.wait_until(Activity::Done);
    let sent = model.requests().pop().unwrap().body.to_string();
    assert!(sent.contains("All fine") && sent.contains("And now?"));
    let whole = [
        user("How is it?"),
        assistant("All fine"),
        user("And now?"),
        assistant("Still so"),
    ];
    assert_eq!(app.messages(first), whole);
    app.quit();
}

#[test]
fn a_conversation_at_work_is_never_let_go() {
    let folder = TestFolder::new("kept");
    let words = vec!["word "; 60];
    let slow = Reply::answer(&words).slowly(Duration::from_millis(15));
    let model = FakeModel::start(vec![slow]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let first = app.new_session();
    app.say(first, "Talk to me");
    app.wait_until(Activity::Working);
    app.open_others(10);
    change_on_disk(folder.path(), first, "Talk to me", "Sing to me");
    assert_eq!(app.messages(first)[0], user("Talk to me"));
    app.open_others(10);
    app.wait_until(Activity::Done);
    let whole = [user("Sing to me"), assistant(&words.concat())];
    assert_eq!(app.messages(first), whole);
    app.quit();
}

#[test]
fn a_long_conversation_comes_in_pages() {
    let folder = TestFolder::new("pages");
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().into(), &keys);
    let session = app.new_session();
    app.quit();
    let archive = Archive::new(Some(folder.path()));
    for turn in 0..50 {
        let asked = Message::user(MessageId(2 * turn + 1), format!("Question {turn}"));
        let answer = Message {
            id: MessageId(2 * turn + 2),
            role: Role::Assistant,
            blocks: vec![Block::Text(format!("Answer {turn}"))],
        };
        for message in [asked, answer] {
            let history = Vec::new();
            let record = Record::Message { message, history };
            archive.append(session, &record).unwrap();
        }
    }

    let app = App::start(folder.path().into(), &keys);
    app.ask(ClientRequest::OpenSession(session));
    let (mut messages, mut left) = app.wait_for(|event| match event {
        ServerEvent::SessionOpened {
            messages, earlier, ..
        } => Some((messages, earlier.count)),
        _ => None,
    });
    assert_eq!((messages.len(), left), (40, 60));
    for wanted in [Wanted::OnePage, Wanted::Everything] {
        let first = messages[0].id;
        app.ask(ClientRequest::ReadEarlier {
            session,
            before: first,
            wanted,
        });
        let (mut page, before) = app.wait_for(|event| match event {
            ServerEvent::EarlierRead {
                before,
                messages,
                left: still,
                ..
            } => {
                left = still;
                Some((messages, before))
            }
            _ => None,
        });
        assert_eq!(before, first);
        page.append(&mut messages);
        messages = page;
    }
    assert_eq!(left, 0);
    let ids: Vec<u64> = messages.iter().map(|message| message.id.0).collect();
    assert_eq!(ids, (1..=100).collect::<Vec<u64>>());
    app.quit();
}
