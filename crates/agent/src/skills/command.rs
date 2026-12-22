#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Command<'a> {
    pub name: &'a str,
    pub given: &'a str,
}

impl<'a> Command<'a> {
    pub fn read(text: &'a str) -> Option<Self> {
        let rest = text.trim().strip_prefix('/')?;
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (name, given) = rest.split_at(end);
        let known = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.');
        (!name.is_empty() && name.chars().all(known)).then(|| Self {
            name,
            given: given.trim(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_a_slash_and_a_name() {
        let read = |text| Command::read(text).map(|c| (c.name, c.given));
        assert_eq!(read("/review"), Some(("review", "")));
        assert_eq!(
            read(" /db:migrate  up\nand down "),
            Some(("db:migrate", "up\nand down"))
        );
        assert_eq!(read("/usr/bin/env is missing"), None);
        assert_eq!(read("/ review"), None);
        assert_eq!(read("what does /review do?"), None);
    }
}
