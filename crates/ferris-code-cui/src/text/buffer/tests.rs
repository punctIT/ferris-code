use super::*;

fn with(text: &str) -> Buffer {
    let mut buffer = Buffer::default();
    buffer.set(text);
    buffer
}

#[test]
fn letters_go_where_the_cursor_is() {
    let mut buffer = with("țară");
    buffer.go(Step::Left, false, 20);
    buffer.write("X");
    assert_eq!(buffer.text(), "țarXă");
    buffer.erase(Step::Left);
    buffer.go(Step::LineStart, false, 20);
    buffer.erase(Step::Right);
    assert_eq!((buffer.text(), buffer.cursor()), ("ară", 0));
}

#[test]
fn words_and_lines_are_one_step() {
    let mut buffer = with("one two\nthree four");
    buffer.erase(Step::WordLeft);
    assert_eq!(buffer.text(), "one two\nthree ");
    buffer.go(Step::LineStart, false, 20);
    assert_eq!(buffer.cursor(), 8);
    buffer.go(Step::Up, false, 20);
    assert_eq!(buffer.cursor(), 0);
    buffer.go(Step::WordRight, false, 20);
    assert_eq!(buffer.cursor(), 3);
    buffer.go(Step::Down, false, 20);
    assert_eq!(buffer.cursor(), 11);
    assert!(!buffer.go(Step::Down, false, 20));
}

#[test]
fn what_is_selected_is_replaced() {
    let mut buffer = with("fix the bug");
    buffer.go(Step::WordLeft, true, 20);
    assert_eq!(buffer.selected(), Some("bug"));
    buffer.write("test");
    assert_eq!(buffer.text(), "fix the test");
    buffer.select_all();
    buffer.erase(Step::Left);
    assert!(buffer.is_empty());
}

#[test]
fn a_mistake_can_be_taken_back() {
    let mut buffer = Buffer::default();
    for letter in ["a", "b", "c"] {
        buffer.write(letter);
    }
    buffer.write(" pasted text");
    buffer.undo();
    assert_eq!(buffer.text(), "abc");
    buffer.undo();
    assert_eq!(buffer.text(), "");
    buffer.undo();
    assert_eq!(buffer.text(), "");
}

#[test]
fn a_long_line_is_walked_row_by_row() {
    let mut buffer = with("one two three");
    assert_eq!(buffer.spot(8), (1, 5));
    assert!(buffer.go(Step::Up, false, 8));
    assert_eq!(buffer.spot(8), (0, 5));
    assert_eq!(buffer.place_at(0, 99, 8), 7);
}
