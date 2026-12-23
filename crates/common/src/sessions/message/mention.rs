#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mention<'a> {
    pub at: usize,
    pub name: &'a str,
}

impl Mention<'_> {
    pub fn end(&self) -> usize {
        self.at + 1 + self.name.len()
    }
}

pub fn mentions(text: &str) -> impl Iterator<Item = Mention<'_>> {
    let signs = text.match_indices('@').map(|(at, _)| at);
    signs.filter_map(|at| {
        let (before, rest) = (&text[..at], &text[at + 1..]);
        let (name, after) = rest.split_at(rest.find(|c| !in_a_name(c)).unwrap_or(rest.len()));
        let name = name.trim_end_matches(['.', ':']);
        let is_path = after.starts_with(['/', '\\', '@']);
        let is_mention = may_start_after(before) && !is_path && !name.is_empty();
        is_mention.then_some(Mention { at, name })
    })
}

pub fn may_start_after(before: &str) -> bool {
    let last = before.chars().next_back();
    last.is_none_or(|c| c.is_whitespace() || matches!(c, '(' | '[' | '"' | '\''))
}

pub fn in_a_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<&str> {
        mentions(text).map(|mention| mention.name).collect()
    }

    #[test]
    fn a_name_can_stand_anywhere_in_a_message() {
        assert_eq!(names("@reviewer look at this"), ["reviewer"]);
        let text = "Ask (@code-review), then @țăran.\n@docs:writer: go";
        assert_eq!(names(text), ["code-review", "țăran", "docs:writer"]);
        for mention in mentions(text) {
            let written = &text[mention.at..mention.end()];
            assert_eq!(written, format!("@{}", mention.name));
        }
    }

    #[test]
    fn files_and_addresses_are_not_names() {
        assert_eq!(
            names("@src/main.rs @/a.rs me@home.com @\"my notes\""),
            [""; 0]
        );
        assert_eq!(names("a @ b @@ c@"), [""; 0]);
    }
}
