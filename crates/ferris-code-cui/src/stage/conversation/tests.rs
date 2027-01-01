use appcui::graphics::Rect;
use common::{MessageId, ServerEvent, SessionId};

use crate::desk::{Action, Desk};
use crate::samples::{MAIN, Trial};
use crate::stage::conversation::{Conversation, Scroll};
use crate::text::Row;

const HEIGHT: u32 = 12;

fn laid_out(desk: &Desk) -> Conversation {
    let mut conversation = Conversation::default();
    conversation.lay_out(desk, Rect::with_size(0, 0, 70, HEIGHT as u16), 0);
    conversation
}

fn again(conversation: &mut Conversation, desk: &Desk) {
    conversation.lay_out(desk, Rect::with_size(0, 0, 70, HEIGHT as u16), 0);
}

fn more(trial: &Trial, text: &str) {
    trial.hears(ServerEvent::TextDelta {
        session: SessionId(MAIN),
        message: MessageId(2),
        text: text.into(),
    });
}

fn shown(conversation: &Conversation) -> String {
    let first = conversation.first_row();
    let rows = first..first + HEIGHT as usize;
    let text = |row| {
        conversation
            .cells
            .row(row)
            .map_or_else(String::new, Row::text)
    };
    rows.map(|row| text(row) + "\n").collect()
}

#[test]
fn it_follows_the_answer_until_somebody_scrolls() {
    let trial = Trial::in_session("follows");
    let mut conversation = laid_out(&trial.desk.read());
    more(&trial, "\n\nThe very last words.");
    again(&mut conversation, &trial.desk.read());
    assert!(shown(&conversation).contains("The very last words."));

    conversation.scroll(Scroll::Pages(-1));
    let before = shown(&conversation);
    more(&trial, "\n\nAnd even more after them.");
    again(&mut conversation, &trial.desk.read());
    assert_eq!(shown(&conversation), before);

    conversation.scroll(Scroll::End);
    assert!(shown(&conversation).contains("even more"));
}

#[test]
fn the_start_shows_the_first_question() {
    let trial = Trial::in_session("start");
    let mut conversation = laid_out(&trial.desk.read());
    assert!(!conversation.is_at_start());
    conversation.scroll(Scroll::Start);
    assert!(conversation.is_at_start());
    assert!(shown(&conversation).contains("The total of the basket is wrong"));
}

#[test]
fn copied_text_has_no_edges_and_no_broken_lines() {
    let trial = Trial::in_session("copied");
    let mut conversation = laid_out(&trial.desk.read());
    conversation.scroll(Scroll::Start);
    let rows = shown(&conversation);
    let y = rows
        .lines()
        .position(|row| row.contains("The total"))
        .unwrap() as i32;
    conversation.starts_selecting(0, y);
    conversation.selects_to(69, y + 1);
    let text = conversation.selected().unwrap();
    let question = "The total of the basket is wrong when there is a discount. Can you fix it?";
    assert_eq!(text, question);
    conversation.forget_selection();
    assert_eq!(conversation.selected(), None);
}

#[test]
fn a_press_opens_what_is_folded() {
    let trial = Trial::in_session("opens");
    let mut conversation = laid_out(&trial.desk.read());
    conversation.scroll(Scroll::Start);
    let rows = shown(&conversation);
    let y = rows
        .lines()
        .position(|row| row.contains("Thought for"))
        .unwrap() as i32;
    let act = conversation.act_at(10, y).expect("something to press");
    assert!(matches!(*act, Action::Toggle(_)), "{act:?}");
    trial.desk.write().act((*act).clone());
    again(&mut conversation, &trial.desk.read());
    conversation.scroll(Scroll::Start);
    assert!(shown(&conversation).contains("taken off in two places"));
}
