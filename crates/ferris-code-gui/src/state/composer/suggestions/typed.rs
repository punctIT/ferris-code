use std::ops::Range;

use common::{in_a_name, may_start_after, mentions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    Command(String),
    Agent { name: String, place: Range<usize> },
}

impl Typed {
    pub fn at(text: &str, cursor: Option<usize>) -> Option<Self> {
        if let Some(name) = command(text) {
            return Some(Self::Command(name.to_owned()));
        }
        let mut places = text.char_indices().map(|(at, _)| at);
        let cursor = cursor.and_then(|cursor| places.nth(cursor));
        let (before, after) = text.split_at(cursor.unwrap_or(text.len()));
        let at = before.rfind('@')?;
        let name = &before[at + 1..];
        if !may_start_after(&before[..at]) || !name.chars().all(in_a_name) {
            return None;
        }
        let rest = after.find(|c| !in_a_name(c)).unwrap_or(after.len());
        let is_path = after[rest..].starts_with(['/', '\\', '@']);
        (!is_path).then(|| Self::Agent {
            name: name.to_owned(),
            place: at..before.len(),
        })
    }

    pub(super) fn place(&self) -> Range<usize> {
        match self {
            Self::Command(name) => 0..name.len() + 1,
            Self::Agent { place, .. } => place.clone(),
        }
    }

    pub(super) fn key(&self) -> String {
        match self {
            Self::Command(name) => format!("/{name}"),
            Self::Agent { name, place } => format!("{}@{name}", place.start),
        }
    }
}

pub(super) fn command(text: &str) -> Option<&str> {
    let name = text.strip_prefix('/')?;
    (!name.contains(|c: char| c.is_whitespace() || c == '/')).then_some(name)
}

pub(super) fn only_mention(text: &str) -> Option<&str> {
    let mention = mentions(text).next()?;
    let alone = mention.at == 0 && &text[mention.end()..] == " ";
    alone.then_some(mention.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(text: &str, cursor: usize) -> Option<(String, Range<usize>)> {
        match Typed::at(text, Some(cursor))? {
            Typed::Agent { name, place } => Some((name, place)),
            Typed::Command(_) => None,
        }
    }

    #[test]
    fn a_command_is_the_whole_message() {
        assert_eq!(command("/re"), Some("re"));
        assert_eq!(command("/usr/bin"), None);
        assert_eq!(command("/review now"), None);
        assert_eq!(command(" /re"), None);
        assert_eq!(Typed::at("/re", None), Some(Typed::Command("re".into())));
    }

    #[test]
    fn an_agent_is_the_name_at_the_cursor() {
        assert_eq!(agent("@", 1), Some((String::new(), 0..1)));
        assert_eq!(agent("ask @rev now", 8), Some(("rev".into(), 4..8)));
        assert_eq!(agent("ask @rev now", 6), Some(("r".into(), 4..6)));
        assert_eq!(agent("ask @rev now", 12), None);
        assert_eq!(agent("ask @rev now", 4), None);
        assert_eq!(agent("țară @țap", 9), Some(("țap".into(), 7..12)));
        assert_eq!(agent("me@home", 7), None);
        assert_eq!(agent("@src/main.rs", 4), None);
    }

    #[test]
    fn a_mention_alone_waits_for_its_task() {
        assert_eq!(only_mention("@reviewer "), Some("reviewer"));
        assert_eq!(only_mention("@reviewer"), None);
        assert_eq!(only_mention("@reviewer a"), None);
        assert_eq!(only_mention("Ask @reviewer "), None);
    }
}
