use tokio::sync::mpsc::UnboundedReceiver;

use super::*;
use crate::subagent::post_office::mailbox::*;

impl Mailbox {
    fn tell(&self, to: &str, text: &str) -> Result<Sent, String> {
        self.write(to, text, false)
    }
}

fn team(works: &[(&str, bool)]) -> (Mailbox, Vec<Mailbox>, UnboundedReceiver<usize>) {
    let main = Mailbox::of_main(&["Old work".into()], Vec::new());
    let calls = main.post().open();
    let joined = works.iter();
    let joined = joined.map(|(name, works)| {
        let name = main.post().name_for(name);
        main.post().join(&name, *works, false)
    });
    let joined = joined.collect();
    (main, joined, calls)
}

fn texts(mail: &Mailbox) -> Vec<(String, String)> {
    let letters = mail.open().into_iter();
    letters
        .map(|letter| (letter.from.name().to_owned(), letter.text))
        .collect()
}

#[test]
fn a_message_waits_until_it_is_read() {
    let (main, team, _calls) = team(&[("Write it", true), ("Test it", true)]);
    let [writer, tester] = &team[..] else {
        panic!("two agents");
    };
    let sent = tester.tell(" \"write IT\" ", " Line 3 is wrong ").unwrap();
    assert_eq!(
        (sent.letter.to.name(), sent.what_happens),
        ("Write it", AT_WORK)
    );
    assert!(writer.has_letters() && !tester.has_letters());
    let from = "Test it".to_owned();
    assert_eq!(texts(writer), [(from.clone(), "Line 3 is wrong".into())]);
    assert!(!writer.has_letters());

    assert_eq!(tester.tell("main", "Hi").unwrap().what_happens, TO_MAIN);
    assert_eq!(texts(&main), [(from, "Hi".into())]);
    assert_eq!(
        main.tell("all", "Stop at noon").unwrap().letter.to,
        Correspondent::Everyone
    );
    assert_eq!(
        texts(writer),
        [("main agent".into(), "Stop at noon".into())]
    );
    assert_eq!(texts(tester).len(), 1);
}

#[test]
fn someone_who_is_done_is_called_back_once() {
    let (main, team, mut calls) = team(&[("Write it", true), ("Test it", true)]);
    let post = main.post();
    post.leaves(team[0].whose(), Leaves::Done);
    assert_eq!(post.away(), 1);
    let sent = team[1].tell("Write it", "Fix line 3").unwrap();
    assert_eq!(sent.what_happens, GOES_ON_BESIDE);
    assert_eq!(post.away(), 2);
    let again = team[1].tell("Write it", "And line 4").unwrap();
    assert_eq!(again.what_happens, AT_WORK);
    assert_eq!(calls.try_recv(), Ok(team[0].whose()));
    assert!(calls.try_recv().is_err());
    assert_eq!(texts(&team[0]).len(), 2);

    team[1].tell("Write it", "One more").unwrap();
    post.leaves(team[0].whose(), Leaves::Done);
    assert_eq!(calls.try_recv(), Ok(team[0].whose()));
    assert_eq!(post.away(), 2);

    let old = main.tell("old work", "Go on").unwrap();
    assert_eq!(
        (old.letter.to.name(), old.what_happens),
        ("Old work", GOES_ON)
    );
    assert_eq!(calls.try_recv(), Ok(1));
}

#[test]
fn only_the_main_agent_calls_back_who_the_user_stopped() {
    let (main, team, mut calls) = team(&[("Write it", true), ("Test it", true)]);
    team[1].tell("Write it", "Fix line 3").unwrap();
    main.post().leaves(team[0].whose(), Leaves::Stopped);
    assert!(calls.try_recv().is_err() && !team[0].has_letters());
    let refused = team[1].tell("Write it", "Fix line 3").unwrap_err();
    assert!(refused.contains("The user stopped"));
    assert!(main.tell("Write it", "Fix line 3").is_ok());
    assert!(calls.try_recv().is_ok());
}

#[test]
fn a_talk_without_end_is_cut_short() {
    let (main, team, _calls) = team(&[("Write it", true), ("Test it", true)]);
    main.post().leaves(team[0].whose(), Leaves::Done);
    for _ in 0..MOST_CALLS {
        team[1].tell("Write it", "Again").unwrap();
        team[0].open();
        main.post().leaves(team[0].whose(), Leaves::Done);
        team[1].open();
    }
    let refused = team[1].tell("Write it", "Again").unwrap_err();
    assert!(refused.contains("many times"));
    for _ in MOST_CALLS..MOST_LETTERS {
        team[1].tell("main", "Hi").unwrap();
    }
    assert!(team[1].tell("main", "Hi").unwrap_err().contains("enough"));
    team[1].heard_the_user();
    let answer = team[1].answer(&"lungă".repeat(2000));
    assert!(answer[0].text.ends_with(CUT) && answer[0].text.len() <= LONGEST_LETTER);
    assert!(main.tell("Test it", &"long".repeat(2000)).is_err());
    assert!(main.tell("Test it", " ").is_err());
}

#[test]
fn a_question_is_always_answered_once() {
    let (main, team, mut calls) = team(&[("Write it", true), ("Test it", false)]);
    let [writer, tester] = &team[..] else {
        panic!("two agents");
    };
    let asked = tester.write("Write it", "Which port?", true).unwrap();
    assert_eq!(asked.what_happens, ANSWERS);
    main.post().leaves(tester.whose(), Leaves::Done);
    assert!(writer.owes() && texts(writer).len() == 1);
    let sent = writer.answer(" Port 3000 ");
    assert_eq!(
        (sent.len(), sent[0].to.name(), &*sent[0].text),
        (1, "Test it", "Port 3000")
    );
    assert_eq!(calls.try_recv(), Ok(tester.whose()));
    assert_eq!(texts(tester), [("Write it".into(), "Port 3000".into())]);
    assert!(!writer.owes() && writer.answer("Again").is_empty());

    writer.heard_the_user();
    assert_eq!(writer.answer("Blue now")[0].to, Correspondent::User);
    writer.heard_the_user();
    assert_eq!(writer.tell("user", "Soon").unwrap().what_happens, TO_USER);
    assert!(writer.answer("Blue now").is_empty());
    main.heard_the_user();
    assert!(main.answer("Hi").is_empty() && main.tell("user", "Hi").is_err());

    tester.write("Write it", "And the host?", true).unwrap();
    writer.tell("Test it", "localhost").unwrap();
    assert!(!writer.owes());
    tester.write("main", "May I?", true).unwrap();
    assert!(main.owes());
    assert_eq!(main.answer("Yes")[0].to.name(), "Test it");
    main.write("Write it", "Blue", true).unwrap();
    assert!(!writer.owes());
}

#[test]
fn names_are_never_the_same() {
    let (main, _team, _calls) = team(&[("Test it", true), ("test it", true), ("Main", false)]);
    let refused = main.tell("somebody", "Hi").unwrap_err();
    assert!(refused.ends_with("write to: Old work, Test it, test it 2, Main 2."));
    assert_eq!(
        main.tell("it 2", "Hi").unwrap().letter.to.name(),
        "test it 2"
    );
    assert!(main.tell("it", "Hi").is_err());
    let alone = Mailbox::of_main(&[], Vec::new());
    assert!(!alone.may_write());
    assert!(alone.tell("all", "Hi").is_err() && alone.tell("x", "Hi").is_err());
}

#[test]
fn everyone_in_a_team_knows_the_others() {
    let (main, lookers, _calls) = team(&[("Look here", false), ("Look there", false)]);
    assert!(lookers.iter().all(Mailbox::may_write));
    let met = lookers[0].meets().unwrap();
    assert!(met.starts_with("[Beside you in the team: \"Look there\". Write to them"));
    assert_eq!(lookers[0].meets(), None);
    let writer = main.post().join("Write it", true, false);
    assert!(lookers[0].meets().unwrap().contains("team: \"Write it\"."));
    assert!(lookers[0].may_write() && writer.may_write());
    main.post().leaves(lookers[1].whose(), Leaves::Done);
    let met = writer.meets().unwrap();
    assert!(met.contains("\"Look here\"") && !met.contains("Look there"));
    main.post().leaves(writer.whose(), Leaves::Done);
    let tester = main.post().join("Test it", true, false);
    assert!(tester.meets().unwrap().contains("\"Write it\" (done)"));
    assert!(lookers[0].may_write());
}
