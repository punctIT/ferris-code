use common::{PageItem, PageSeen};
use serde::Deserialize;

pub const FIND: &str = include_str!("find.js");
pub const FILL: &str = include_str!("fill.js");
pub const SCROLL: &str = include_str!("scroll.js");
pub const OUTLINE: &str = include_str!("outline.js");

pub const NOT_DONE: &str = "The page didn't let this be done. Look at it again with see_page.";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Reply {
    pub trouble: Option<Trouble>,
    pub choices: Vec<String>,
    pub x: f64,
    pub y: f64,
    pub by_script: bool,
    pub is_done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Trouble {
    Gone,
    Off,
    Hidden,
    Covered,
    NoField,
    Secret,
    Choice,
}

#[derive(Deserialize)]
pub struct Outline {
    text: String,
    above: u32,
    goes_on: bool,
    items: Vec<PageItem>,
}

impl Reply {
    pub fn read(written: &str) -> Result<Self, String> {
        let reply = serde_json::from_str(written).unwrap_or(None::<Self>);
        let reply = reply.ok_or(NOT_DONE)?;
        match reply.trouble {
            Some(trouble) => Err(explained(trouble, &reply.choices)),
            None => Ok(reply),
        }
    }
}

impl Outline {
    pub fn of(self, address: String, title: String) -> PageSeen {
        PageSeen {
            address,
            title,
            text: self.text,
            above: self.above,
            goes_on: self.goes_on,
            items: self.items,
            picture: None,
        }
    }
}

fn explained(trouble: Trouble, choices: &[String]) -> String {
    let why = match trouble {
        Trouble::Gone => "That item isn't on the page any more. Look again with see_page.",
        Trouble::Off => "It is turned off now, so nothing happens there.",
        Trouble::Hidden => "It can't be seen now. Look again with see_page.",
        Trouble::Covered => {
            "Something on the page covers it, such as a window that has to be closed first. Look again with see_page."
        }
        Trouble::NoField => "Nothing can be written there.",
        Trouble::Secret => "Only the user types passwords, card numbers and codes.",
        Trouble::Choice if choices.is_empty() => "The page doesn't take this value.",
        Trouble::Choice => {
            return format!("Give one of these in text: {}.", choices.join(", "));
        }
    };
    why.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stops_the_hand_is_explained() {
        let why = Reply::read(r#"{"trouble":"Covered"}"#).unwrap_err();
        assert!(why.contains("covers it"));
        let choices = r#"{"trouble":"Choice","choices":["Red","Blue"]}"#;
        assert_eq!(
            Reply::read(choices).unwrap_err(),
            "Give one of these in text: Red, Blue."
        );
        assert_eq!(Reply::read("null").unwrap_err(), NOT_DONE);
        assert!(Reply::read(r#"{"is_done":true}"#).unwrap().is_done);
    }
}
