use std::collections::BTreeMap;

use common::Origin;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::mcp::definition::{Definition, Place};
use crate::project::workspace::Boundary;
use crate::prompts::markdown::Shelf;
use crate::provider::Key;

pub const FILE: &str = ".mcp.json";
const MOST: usize = 50;
const NOT_JSON: &str = "The file .mcp.json can't be read: it isn't valid JSON.";
const NOTHING: &str = "It needs a command to start, or an address.";
const OLD_KIND: &str =
    "It uses an older kind of link (sse) that ferris-code can't use. Look for its newer address.";
const OTHER_KIND: &str = "It uses a kind of link that ferris-code doesn't know.";

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "type")]
    kind: Option<String>,
    command: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, Value>,
    url: Option<String>,
    #[serde(default)]
    headers: BTreeMap<String, Value>,
}

pub fn in_project(project: &Boundary) -> Vec<Definition> {
    let Some((_, text)) = Shelf::Project(project).read(FILE) else {
        return Vec::new();
    };
    in_text(&text, Origin::Project).unwrap_or_else(|| {
        vec![Definition {
            name: FILE.into(),
            origin: Origin::Project,
            place: Place::Wrong(NOT_JSON.into()),
        }]
    })
}

pub fn in_text(text: &str, origin: Origin) -> Option<Vec<Definition>> {
    let text = text.trim_start_matches('\u{feff}').trim();
    let whole: Value = match serde_json::from_str(text) {
        Ok(whole) => whole,
        Err(_) => serde_json::from_str(&format!("{{{text}}}")).ok()?,
    };
    let servers = servers_in(&whole)?.iter().take(MOST);
    let servers = servers.map(|(name, entry)| Definition {
        name: name.trim().to_owned(),
        origin,
        place: place(entry),
    });
    Some(servers.collect())
}

fn servers_in(whole: &Value) -> Option<&Map<String, Value>> {
    let whole = whole.as_object()?;
    let known = ["mcpServers", "servers"];
    let named = known.iter().find_map(|name| whole.get(*name));
    match named {
        Some(servers) => servers.as_object(),
        None => whole.values().all(is_entry).then_some(whole),
    }
}

fn is_entry(value: &Value) -> bool {
    value.get("command").is_some() || value.get("url").is_some()
}

fn place(entry: &Value) -> Place {
    let entry = match Entry::deserialize(entry) {
        Ok(entry) => entry,
        Err(err) => return Place::Wrong(format!("It isn't written right: {err}.")),
    };
    let kind = entry.kind.as_deref();
    match (entry.command, entry.url) {
        (Some(command), _) if matches!(kind, None | Some("stdio")) => Place::Program {
            command,
            args: entry.args,
            env: values(entry.env),
        },
        (_, Some(url)) => match kind {
            None | Some("http" | "streamable-http") => Place::Address {
                url,
                headers: values(entry.headers),
            },
            Some("sse") => Place::Wrong(OLD_KIND.into()),
            Some(_) => Place::Wrong(OTHER_KIND.into()),
        },
        _ => Place::Wrong(NOTHING.into()),
    }
}

fn values(written: BTreeMap<String, Value>) -> BTreeMap<String, Key> {
    let written = written.into_iter();
    let values = written.map(|(name, value)| {
        let value = match value {
            Value::String(text) => text,
            other => other.to_string(),
        };
        (name, Key::new(&value))
    });
    values.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::TestFolder;

    fn read(text: &str) -> Vec<(String, Place)> {
        let found = in_text(text, Origin::Personal).unwrap();
        found.into_iter().map(|d| (d.name, d.place)).collect()
    }

    fn keys<const N: usize>(values: [(&str, &str); N]) -> BTreeMap<String, Key> {
        values.map(|(n, v)| (n.to_owned(), Key::new(v))).into()
    }

    #[test]
    fn programs_and_addresses_are_read() {
        let found = read(
            r#"{ "mcpServers": {
                "files": { "command": "npx", "args": ["-y", "server"], "env": { "PORT": 80 } },
                "docs": { "type": "http", "url": "https://example.com/mcp",
                          "headers": { "Authorization": "Bearer ${TOKEN}" } }
            } }"#,
        );
        let docs = Place::Address {
            url: "https://example.com/mcp".into(),
            headers: keys([("Authorization", "Bearer ${TOKEN}")]),
        };
        let files = Place::Program {
            command: "npx".into(),
            args: vec!["-y".into(), "server".into()],
            env: keys([("PORT", "80")]),
        };
        assert_eq!(found, [("files".into(), files), ("docs".into(), docs)]);
    }

    #[test]
    fn what_a_page_shows_can_be_pasted_as_it_is() {
        let bare = r#""files": { "command": "npx" }"#;
        for text in [
            bare.to_owned(),
            format!("{{ {bare} }}"),
            format!("{{ \"servers\": {{ {bare} }} }}"),
            format!("\"mcpServers\": {{ {bare} }}"),
        ] {
            let found = read(&text);
            assert_eq!(found.len(), 1, "{text}");
            assert_eq!(found[0].0, "files");
        }
        assert_eq!(in_text("npx -y server", Origin::Personal), None);
        assert_eq!(in_text(r#"{ "a": 1 }"#, Origin::Personal), None);
    }

    #[test]
    fn a_wrong_one_says_why_and_leaves_the_others_alone() {
        let found = read(
            r#"{ "mcpServers": {
                "a": { "args": [] },
                "b": { "type": "sse", "url": "https://example.com/sse" },
                "c": { "command": ["npx"] },
                "d": { "type": "ws", "url": "wss://example.com" },
                "e": { "url": "https://example.com" }
            } }"#,
        );
        let why = |place: &Place| match place {
            Place::Wrong(why) => why.clone(),
            _ => String::new(),
        };
        let why: Vec<String> = found.iter().map(|(_, place)| why(place)).collect();
        assert_eq!(why[..2], [NOTHING, OLD_KIND]);
        assert!(why[2].contains("isn't written right"));
        assert_eq!(why[3..], [OTHER_KIND, ""]);
    }

    #[test]
    fn the_file_of_a_project_is_found() {
        let folder = TestFolder::new("mcp-file");
        folder.write("app/a.txt", "");
        let project = Boundary::new(&folder.path().join("app")).unwrap();
        assert!(in_project(&project).is_empty());
        folder.write("app/.mcp.json", "{ broken");
        let broken = in_project(&project);
        assert_eq!(broken[0].place, Place::Wrong(NOT_JSON.into()));
        folder.write(
            "app/.mcp.json",
            "\u{feff}{ \"mcpServers\": { \"files\": { \"command\": \"npx\" } } }",
        );
        let found = in_project(&project);
        assert_eq!(
            (found[0].name.as_str(), found[0].origin),
            ("files", Origin::Project)
        );
    }
}
