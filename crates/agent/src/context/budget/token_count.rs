use common::Picture;

use crate::provider::{ChatMessage, Original, ToolSpec};

const AROUND_A_MESSAGE: u32 = 6;
const AROUND_A_TOOL: u32 = 12;
const AROUND_A_PICTURE: u32 = 100;
const PIXELS_IN_A_TOKEN: u32 = 700;

pub(in crate::context) fn of_text(text: &str) -> u32 {
    let mut costly = 0;
    let mut foreign = 0;
    for byte in text.bytes() {
        costly += u32::from(byte.is_ascii_digit());
        foreign += u32::from(byte >= 0xC0);
    }
    of_bytes(text.len()) + costly * 3 / 10 + foreign / 2
}

fn of_bytes(bytes: usize) -> u32 {
    let bytes = u32::try_from(bytes).unwrap_or(u32::MAX);
    (bytes / 7).saturating_mul(2)
}

pub(in crate::context) fn of_tool(tool: &ToolSpec) -> u32 {
    let size = tool.name.len() + tool.description.len();
    of_bytes(size + tool.parameters.to_string().len()) + AROUND_A_TOOL
}

pub(in crate::context) fn of_message(message: &ChatMessage, a_picture: Option<u32>) -> u32 {
    let calls = message.calls().iter();
    let calls: u32 = calls
        .map(|call| of_bytes(call.name.len()) + of_text(&call.arguments) + AROUND_A_MESSAGE)
        .sum();
    let pictures = message.pictures().iter();
    let pictures: u32 = pictures
        .map(|picture| a_picture.unwrap_or_else(|| of_picture(picture)))
        .sum();
    let thoughts = message.original().map_or(0, Original::length_of_words);
    of_text(message.content()) + of_bytes(thoughts) + calls + pictures + AROUND_A_MESSAGE
}

fn of_picture(picture: &Picture) -> u32 {
    picture.width.saturating_mul(picture.height) / PIXELS_IN_A_TOKEN + AROUND_A_PICTURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_foreign_letters_cost_more() {
        assert_eq!(of_text(""), 0);
        let [plain, numbers, foreign] =
            ["word ".repeat(70), "12345".repeat(70), "șțăîâ".repeat(35)]
                .map(|text| (text.len(), of_text(&text)));
        assert_eq!(plain, (350, 100));
        assert!(numbers.0 == 350 && numbers.1 > 190);
        assert!(foreign.0 == 350 && foreign.1 > 180);
    }

    #[test]
    fn a_picture_costs_what_the_provider_says() {
        let picture = Picture {
            file: "1/a.png".into(),
            name: "a.png".into(),
            width: 700,
            height: 800,
        };
        let shown = ChatMessage::user("Look").with_pictures(vec![picture]);
        assert_eq!(of_message(&shown, None), 906);
        assert_eq!(of_message(&shown, Some(2048)), 2054);
    }
}
