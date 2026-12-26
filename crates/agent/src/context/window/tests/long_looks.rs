use crate::context::window::tests::*;

const BIG: usize = 12_000;

fn steps(window: &mut Window, ids: &[&str], size: usize) {
    for id in ids {
        step(id, size).into_iter().for_each(|message| {
            window.push(message);
        });
    }
}

fn working(pays_for_all: bool) -> Window {
    let talk = vec![system(), ChatMessage::user("Start it")];
    let mut window = Window::new(talk, Budget::of(100_000), &[]);
    window.pays_for_all(pays_for_all);
    steps(&mut window, &["guide"], BIG);
    window
}

fn sent(window: &Window, id: &str) -> usize {
    let mut found = window
        .messages()
        .iter()
        .filter(|m| m.content().starts_with(id));
    found.next().unwrap().content().len()
}

#[test]
fn a_long_look_is_not_paid_for_again_and_again() {
    let mut window = working(true);
    steps(&mut window, &["1", "2", "3", "4", "5"], 100);
    assert_eq!(sent(&window, "guide"), BIG);
    steps(&mut window, &["6"], 100);
    assert!(sent(&window, "guide") < 1000);
    let cut = &window.messages()[3];
    assert!(cut.content().ends_with(CUT));
    let again = Window::new(window.talk.clone(), Budget::of(100_000), &[]);
    assert_eq!(sent(&again, "guide"), BIG);
}

#[test]
fn where_the_start_is_reused_nothing_changes() {
    let mut window = working(false);
    steps(&mut window, &["1", "2", "3", "4", "5", "6", "7"], 100);
    assert_eq!(sent(&window, "guide"), BIG);
}

#[test]
fn what_it_works_on_and_what_a_command_wrote_stay() {
    let named = |id: &str, name: &str, path: &str| {
        let [mut asks, found] = step(id, BIG);
        if let ChatMessage::Assistant { calls, .. } = &mut asks {
            calls[0].name = name.into();
            calls[0].arguments = serde_json::json!({ "path": path }).to_string();
        }
        [asks, found]
    };
    let mut window = working(true);
    for message in [
        named("page", "read_file", "a.html"),
        named("built", "run_command", "b"),
        named("change", "edit_file", "a.html"),
    ] {
        message.into_iter().for_each(|message| window.push(message));
    }
    steps(&mut window, &["1", "2", "3", "4", "5", "6"], 100);
    assert!(sent(&window, "guide") < 1000);
    assert_eq!([sent(&window, "page"), sent(&window, "built")], [BIG, BIG]);
}
