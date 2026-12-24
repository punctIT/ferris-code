use super::*;
use crate::context::window::forgetting::{OLD_PAGE, OLD_REPORT};
use crate::provider::Call;

fn fit(most: u32, talk: &[ChatMessage]) -> Vec<ChatMessage> {
    let window = Window::new(talk.to_vec(), Budget::of(most), &[]);
    window.messages().to_vec()
}

fn system() -> ChatMessage {
    ChatMessage::system("Be brief.")
}

fn step(id: &str, size: usize) -> [ChatMessage; 2] {
    [
        ChatMessage::Assistant {
            content: String::new(),
            calls: vec![Call {
                id: id.into(),
                name: "read_file".into(),
                arguments: "{}".into(),
            }],
            original: None,
        },
        ChatMessage::Tool {
            call: id.into(),
            content: format!("{id}{}", "x".repeat(size.saturating_sub(id.len()))),
            failed: false,
            pictures: Vec::new(),
        },
    ]
}

fn calls_have_results(list: &[ChatMessage]) -> bool {
    let made = list.iter().flat_map(ChatMessage::calls).map(|c| &c.id);
    let answered = list.iter().filter_map(|m| match m {
        ChatMessage::Tool { call, .. } => Some(call),
        _ => None,
    });
    made.eq(answered)
}

#[test]
fn a_short_talk_is_sent_whole() {
    let talk = [
        system(),
        ChatMessage::user("a"),
        ChatMessage::assistant("b"),
        ChatMessage::user("c"),
    ];
    assert_eq!(fit(8000, &talk), talk);
}

#[test]
fn the_oldest_questions_go_first_with_their_answers() {
    let long = "x".repeat(700);
    let talk = [
        system(),
        ChatMessage::user(&long),
        ChatMessage::assistant(&long),
        ChatMessage::user("second"),
        ChatMessage::assistant(&long),
        ChatMessage::user("third"),
    ];
    let sent = fit(600, &talk);
    assert_eq!(sent, [&talk[..1], &talk[3..]].concat());
    let sent = fit(400, &talk);
    assert_eq!(sent, [system(), ChatMessage::user("third")]);
}

#[test]
fn the_newest_question_is_always_sent() {
    let huge = ChatMessage::user("x".repeat(100_000));
    let talk = [
        system(),
        ChatMessage::user("a"),
        ChatMessage::assistant("b"),
        huge.clone(),
    ];
    assert_eq!(fit(100, &talk), [system(), huge]);
}

#[test]
fn old_results_go_before_what_was_asked() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    for id in ["a", "b", "c"] {
        talk.extend(step(id, 7000));
    }
    let sent = fit(6000, &talk);
    assert_eq!(sent.len(), talk.len());
    assert_eq!(sent[3].content(), REMOVED);
    assert_eq!(sent[5].content(), REMOVED);
    assert_eq!(sent[7], talk[7]);
    assert!(calls_have_results(&sent));
}

#[test]
fn a_result_that_comes_again_is_sent_once() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    for id in ["a", "b", "a", "a"] {
        talk.extend(step(id, 2000));
    }
    let texts = |sent: &[ChatMessage]| {
        let results = sent
            .iter()
            .filter(|m| matches!(m, ChatMessage::Tool { .. }));
        results.map(|m| m.content().to_owned()).collect::<Vec<_>>()
    };
    let whole = texts(&talk);
    let expected = [&whole[0], &whole[1], AS_BEFORE, AS_BEFORE];
    assert_eq!(texts(&fit(100_000, &talk)), expected);

    let mut window = Window::new(talk[..4].to_vec(), Budget::of(100_000), &[]);
    for message in &talk[4..] {
        window.push(message.clone());
    }
    assert_eq!(texts(window.messages()), expected);

    let tight = fit(1500, &talk);
    assert_eq!(texts(&tight), [AS_LATER, REMOVED, AS_LATER, &whole[3]]);
    assert!(calls_have_results(&tight));
}

#[test]
fn a_very_long_turn_loses_whole_steps() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    for i in 0..60 {
        talk.extend(step(&i.to_string(), 90));
    }
    let mut window = Window::new(talk.clone(), Budget::of(1200), &[]);
    let sent = window.messages().to_vec();
    assert!(sent.len() < talk.len() && calls_have_results(&sent));
    assert_eq!(sent[..2], talk[..2]);
    assert_eq!(sent.last(), talk.last());

    for message in step("next", 90) {
        window.push(message);
    }
    assert_eq!(window.messages()[..sent.len()], sent);
    assert!(window.shrink());
    assert!(calls_have_results(window.messages()));
}

#[test]
fn even_the_newest_result_is_cut_when_nothing_else_helps() {
    let picture = common::Picture {
        file: "1/page.png".into(),
        name: "page.png".into(),
        width: 603,
        height: 800,
    };
    let [call, _] = step("1", 0);
    let page = |size| ChatMessage::Tool {
        call: "1".into(),
        content: "x".repeat(size),
        failed: false,
        pictures: vec![picture.clone()],
    };
    let talk = |size| vec![system(), ChatMessage::user("See"), call.clone(), page(size)];
    let budget = Budget::of(3000).with_a_picture_of(Some(2048));
    let sent = Window::new(talk(900), budget, &[]);
    let result = sent.messages().last().unwrap();
    assert!(result.pictures().is_empty() && result.content().ends_with(NO_ROOM));
    assert!(result.content().starts_with(&"x".repeat(900)));

    let mut sent = Window::new(talk(30_000), budget, &[]);
    assert!(sent.tokens() <= budget.room());
    assert!(sent.messages().last().unwrap().content().contains("[…]"));
    let before = sent.tokens();
    assert!(sent.shrink() && sent.tokens() < before);
    assert_eq!(sent.messages()[1], ChatMessage::user("See"));
}

#[test]
fn the_count_of_the_provider_corrects_the_guess() {
    let talk = vec![system(), ChatMessage::user("x".repeat(3500))];
    let mut window = Window::new(talk, Budget::of(4000), &[]);
    let guess = window.tokens();
    window.learn(guess * 3 / 2);
    assert!(window.tokens().abs_diff(guess * 3 / 2) < 20);
    window.learn(3);
    assert!(window.tokens() > guess);
    for message in step("1", 6000) {
        window.push(message);
    }
    assert!(window.tokens() <= 3000);
    assert!(window.messages().last().unwrap().content().len() < 6000);
}

#[test]
fn only_the_newest_look_at_a_page_is_sent_when_room_is_tight() {
    let look = |id: &str, size: usize, failed: bool| {
        let call = Call {
            id: id.into(),
            name: "use_page".into(),
            arguments: "{}".into(),
        };
        let asks = ChatMessage::Assistant {
            content: String::new(),
            calls: vec![call],
            original: None,
        };
        let page = ChatMessage::Tool {
            call: id.into(),
            content: "x".repeat(size),
            failed,
            pictures: Vec::new(),
        };
        [asks, page]
    };
    let mut talk = vec![system(), ChatMessage::user("Play it")];
    talk.extend(look("1", 900, false));
    let sent = |most: u32| {
        let mut window = Window::new(talk.clone(), Budget::of(most), &[]);
        for message in [look("2", 800, false), look("3", 40, true)].concat() {
            window.push(message);
        }
        let sent = window.messages().iter();
        let sent = sent.filter(|m| matches!(m, ChatMessage::Tool { .. }));
        sent.map(|m| m.content().len()).collect::<Vec<_>>()
    };
    assert_eq!(sent(8000), [OLD_PAGE.len(), 800, 40]);
    assert_eq!(sent(100_000), [900, 800, 40]);
}

fn summary() -> ChatMessage {
    ChatMessage::Summary {
        content: "- They like tabs".into(),
    }
}

#[test]
fn a_talk_starts_at_its_last_summary() {
    let talk = [
        system(),
        ChatMessage::user("a"),
        summary(),
        ChatMessage::assistant("b"),
        summary(),
        ChatMessage::user("c"),
    ];
    assert_eq!(fit(8000, &talk), [&talk[..1], &talk[4..]].concat());
    let long = ChatMessage::assistant("x".repeat(3000));
    let more = [&talk[..], &[long], &[ChatMessage::user("d")]].concat();
    let sent = fit(900, &more);
    assert_eq!(sent, [system(), summary(), ChatMessage::user("d")]);
}

#[test]
fn older_turns_are_parted_from_the_newest_question() {
    let long = "x".repeat(3000);
    let mut talk = vec![system()];
    for _ in 0..3 {
        talk.extend([ChatMessage::user("why"), ChatMessage::assistant(&long)]);
    }
    talk.push(ChatMessage::user("last"));
    let mut window = Window::new(talk.clone(), Budget::of(3000), &[]);
    let parting = window.parting().unwrap();
    assert_eq!(parting.old, talk[1..7]);
    let fresh = window.replace(parting, summary());
    assert_eq!(fresh, [summary(), ChatMessage::user("last")]);
    assert_eq!(window.messages(), [vec![system()], fresh].concat());
    assert!(window.parting().is_none());
}

#[test]
fn a_long_turn_keeps_its_question_and_its_last_step() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    for i in 0..60 {
        talk.extend(step(&i.to_string(), 90));
    }
    let mut window = Window::new(talk.clone(), Budget::of(1200), &[]);
    let parting = window.parting().unwrap();
    assert_eq!(parting.old, talk[1..talk.len() - 2]);
    let fresh = window.replace(parting, summary());
    let kept = [&[summary(), talk[1].clone()], &talk[talk.len() - 2..]].concat();
    assert_eq!(fresh, kept);
    assert!(calls_have_results(window.messages()));
}

#[test]
fn nothing_is_parted_while_it_fits_or_when_it_would_not_help() {
    let short = [ChatMessage::user("a"), ChatMessage::assistant("b")];
    assert!(
        Window::new(short.to_vec(), Budget::of(8000), &[])
            .parting()
            .is_none()
    );
    let huge = [
        ChatMessage::user("a"),
        ChatMessage::assistant("b"),
        ChatMessage::user("x".repeat(100_000)),
    ];
    assert!(
        Window::new(huge.to_vec(), Budget::of(8000), &[])
            .parting()
            .is_none()
    );
}

#[test]
fn a_report_is_not_a_question_and_goes_before_one() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    talk.extend(step("a", 50));
    talk.push(ChatMessage::report("r".repeat(7000)));
    talk.extend(step("b", 5000));
    let sent = fit(4000, &talk);
    assert_eq!(sent[1], talk[1]);
    assert!(sent.contains(&ChatMessage::report(OLD_REPORT)));
    talk.truncate(5);
    let sent = fit(1000, &talk);
    assert_eq!(sent.len(), talk.len());
    assert!(sent[4].content().len() < 4000);
}
