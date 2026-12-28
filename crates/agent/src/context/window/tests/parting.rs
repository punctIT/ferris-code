use crate::context::window::tests::*;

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
fn a_long_turn_keeps_its_question_and_its_last_steps() {
    let mut talk = vec![system(), ChatMessage::user("Look around")];
    for i in 0..60 {
        talk.extend(step(&i.to_string(), 90));
    }
    let mut window = Window::new(talk.clone(), Budget::of(1200), &[]);
    let parting = window.parting().unwrap();
    let end = parting.old.len() + 1;
    let share: u32 = talk[end..].iter().map(|m| window.tokens_in(m)).sum();
    assert!((200..=300).contains(&share), "{share}");
    assert_eq!(parting.old, talk[1..end]);
    let fresh = window.replace(parting, summary());
    assert_eq!(
        fresh,
        [&[summary(), talk[1].clone()], &talk[end..]].concat()
    );
    assert_eq!(window.messages()[1..], fresh);
    assert!(calls_have_results(window.messages()));
}

#[test]
fn the_end_of_the_last_turn_is_kept_for_the_next_question() {
    let long = "x".repeat(3000);
    let mut talk = vec![system()];
    for _ in 0..3 {
        talk.extend([ChatMessage::user("why"), ChatMessage::assistant(&long)]);
    }
    talk.push(ChatMessage::user("Blue or red?"));
    talk.extend(step("a", 200));
    talk.push(ChatMessage::assistant("Blue"));
    talk.push(ChatMessage::user("Do it"));
    let mut window = Window::new(talk.clone(), Budget::of(3000), &[]);
    let parting = window.parting().unwrap();
    assert_eq!(parting.old, talk[1..7]);
    let fresh = window.replace(parting, summary());
    assert_eq!(fresh, [&[summary()], &talk[7..]].concat());
    assert_eq!(window.messages()[1..], fresh);
}

#[test]
fn an_old_summary_alone_is_not_worth_another() {
    let notes = ChatMessage::Summary {
        content: "- note ".repeat(900),
    };
    let mut talk = vec![system(), notes, ChatMessage::user("Go on")];
    for i in 0..12 {
        talk.extend(step(&i.to_string(), 90));
    }
    let window = Window::new(talk, Budget::of(3000), &[]);
    assert!(window.sent.len() < window.talk.len());
    assert!(window.parting().is_none());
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
