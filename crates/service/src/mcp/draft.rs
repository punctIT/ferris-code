use std::collections::BTreeMap;

use agent::mcp::{Definition, Place, in_text, words};
use agent::provider::Key;
use common::{McpDraft, McpPlace, Origin};

pub const AUTHORIZATION: &str = "Authorization";
const LONGEST_NAME: usize = 40;

pub enum Written {
    One { place: Place, kept: Vec<String> },
    Pasted(Vec<Definition>),
}

pub fn name(typed: &str) -> Result<String, String> {
    let name = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let allowed = |c: char| c.is_alphanumeric() || " -_.".contains(c);
    if name.is_empty() {
        Err("Give the server a name.".into())
    } else if name.chars().count() > LONGEST_NAME {
        Err(format!(
            "The name can have at most {LONGEST_NAME} characters."
        ))
    } else if !name.chars().all(allowed) {
        Err("The name can have only letters, digits, spaces, dots, - and _.".into())
    } else {
        Ok(name)
    }
}

pub fn read(draft: &McpDraft) -> Result<Written, String> {
    let text = draft.place.text().trim();
    if text.contains('{') && text.contains("\":") {
        let pasted = in_text(text, Origin::Personal);
        let pasted = pasted.filter(|pasted| !pasted.is_empty());
        let pasted = pasted.ok_or("This text has no MCP servers that ferris-code can read.")?;
        return Ok(Written::Pasted(pasted));
    }
    let mut secrets = BTreeMap::new();
    let mut kept = Vec::new();
    for secret in &draft.secrets {
        let name = secret.name.trim();
        let value = secret.value.as_deref().map(str::trim);
        match value.filter(|value| !value.is_empty()) {
            _ if name.is_empty() => {}
            _ if name.contains(['=', ':']) || name.contains(char::is_whitespace) => {
                return Err(format!(
                    "{name} can't be a name: it has a space, = or : in it."
                ));
            }
            Some(value) => {
                secrets.insert(name.to_owned(), Key::new(value));
            }
            None => kept.push(name.to_owned()),
        }
    }
    let place = match &draft.place {
        McpPlace::Program(_) => program(text, secrets)?,
        McpPlace::Address(_) => {
            let key = draft.key.as_deref().map(str::trim);
            match key.filter(|key| !key.is_empty()) {
                Some(key) => {
                    secrets.insert(AUTHORIZATION.into(), Key::new(&with_scheme(key)));
                }
                None if draft.instead_of.is_some() => kept.push(AUTHORIZATION.into()),
                None => {}
            }
            Place::Address {
                url: address(text)?,
                headers: secrets,
            }
        }
    };
    Ok(Written::One { place, kept })
}

fn program(text: &str, env: BTreeMap<String, Key>) -> Result<Place, String> {
    if text.starts_with("http://") || text.starts_with("https://") {
        return Err("This is a link. Choose Link above.".into());
    }
    let mut words = words(text).into_iter();
    let command = words.next();
    let command = command.ok_or("Write the command that starts the server.")?;
    Ok(Place::Program {
        command,
        args: words.collect(),
        env,
    })
}

fn address(text: &str) -> Result<String, String> {
    let wrong = || "Write the link of the server, such as https://example.com/mcp.".to_owned();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return Err(wrong());
    }
    match text.split_once("://") {
        Some(("http" | "https", rest)) if !rest.is_empty() => Ok(text.to_owned()),
        Some(_) => Err(wrong()),
        None => {
            let near = ["localhost", "127.", "192.168.", "10."];
            let near = near.iter().any(|start| text.starts_with(start));
            let scheme = if near { "http" } else { "https" };
            Ok(format!("{scheme}://{text}"))
        }
    }
}

fn with_scheme(key: &str) -> String {
    let known = ["Bearer ", "Basic ", "Token "];
    if known.iter().any(|scheme| key.starts_with(scheme)) {
        key.to_owned()
    } else {
        format!("Bearer {key}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::McpSecret;

    fn draft(place: McpPlace, key: Option<&str>, secrets: &[(&str, Option<&str>)]) -> McpDraft {
        let secrets = secrets.iter().map(|(name, value)| McpSecret {
            name: name.to_string(),
            value: value.map(str::to_owned),
        });
        McpDraft {
            instead_of: None,
            name: "x".into(),
            place,
            key: key.map(str::to_owned),
            secrets: secrets.collect(),
        }
    }

    fn one(draft: &McpDraft) -> (Place, Vec<String>) {
        match read(draft) {
            Ok(Written::One { place, kept }) => (place, kept),
            Ok(Written::Pasted(_)) => panic!("nothing was pasted"),
            Err(why) => panic!("{why}"),
        }
    }

    #[test]
    fn a_command_and_a_link_are_read() {
        let command = McpPlace::Program(r#" npx -y "my server" "#.into());
        let secrets = [("TOKEN", Some(" abc ")), ("OLD", None), (" ", Some("x"))];
        let (place, kept) = one(&draft(command, None, &secrets));
        let expected = Place::Program {
            command: "npx".into(),
            args: vec!["-y".into(), "my server".into()],
            env: [("TOKEN".to_owned(), Key::new("abc"))].into(),
        };
        assert_eq!((place, kept), (expected, vec!["OLD".to_owned()]));

        for (typed, url) in [
            ("mcp.example.com/mcp", "https://mcp.example.com/mcp"),
            ("localhost:3000/mcp", "http://localhost:3000/mcp"),
            ("https://a.b", "https://a.b"),
        ] {
            let link = McpPlace::Address(typed.into());
            let (place, _) = one(&draft(link, Some("abc"), &[]));
            let expected = Place::Address {
                url: url.into(),
                headers: [(AUTHORIZATION.to_owned(), Key::new("Bearer abc"))].into(),
            };
            assert_eq!(place, expected);
        }
    }

    #[test]
    fn what_is_wrong_is_said() {
        let program = |text: &str| draft(McpPlace::Program(text.into()), None, &[]);
        let link = |text: &str| draft(McpPlace::Address(text.into()), None, &[]);
        let why = |draft: &McpDraft| read(draft).err().unwrap();
        assert!(why(&program(" ")).contains("Write the command"));
        assert!(why(&program("https://a.b")).contains("Choose Link"));
        assert!(why(&program(r#"{"a": 1, "b":2}"#)).contains("no MCP servers"));
        assert!(why(&link("ftp://a")).contains("https://"));
        assert!(why(&link("a b")).contains("https://"));
        let spaced = draft(McpPlace::Program("x".into()), None, &[("A B", Some("c"))]);
        assert!(why(&spaced).contains("A B"));
        assert_eq!(name("  My   notes "), Ok("My notes".into()));
        for wrong in ["", "a/b", &"x".repeat(41)] {
            assert!(name(wrong).is_err());
        }
    }

    #[test]
    fn a_pasted_text_can_have_many() {
        let text = r#"{"mcpServers": {"a": {"command": "x"}, "b": {"url": "https://b"}}}"#;
        let pasted = read(&draft(McpPlace::Program(text.into()), None, &[]));
        assert!(matches!(pasted, Ok(Written::Pasted(all)) if all.len() == 2));
    }
}
