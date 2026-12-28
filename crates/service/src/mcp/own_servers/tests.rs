use agent::fake::TestFolder;
use common::{McpPlace, McpSecret};

use super::*;
use crate::storage::MemoryKeys;

fn draft(old: Option<&str>, name: &str, secrets: &[(&str, Option<&str>)]) -> McpDraft {
    let secrets = secrets.iter().map(|(name, value)| McpSecret {
        name: name.to_string(),
        value: value.map(str::to_owned),
    });
    McpDraft {
        instead_of: old.map(str::to_owned),
        name: name.into(),
        place: McpPlace::Program("node server.js".into()),
        key: None,
        secrets: secrets.collect(),
    }
}

fn secrets(own: &OwnServers) -> Vec<(String, String)> {
    let wanted = own.wanted().into_iter();
    let env = wanted.flat_map(|wanted| match wanted.definition.place {
        Place::Program { env, .. } => env,
        _ => BTreeMap::new(),
    });
    env.map(|(name, key)| (name, key.reveal().to_owned()))
        .collect()
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    let of = of.iter();
    of.map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn a_server_comes_back_and_its_keys_are_never_in_the_file() {
    let test = TestFolder::new("own-servers");
    let keys = MemoryKeys::default();
    let load = || OwnServers::load(Some(test.path()), Arc::new(keys.clone()));
    let mut own = load();
    let given = draft(None, " My  notes ", &[("TOKEN", Some("hunter2"))]);
    assert_eq!(own.save(given), Ok(vec!["My notes".to_owned()]));
    let file = std::fs::read_to_string(test.path().join(FILE)).unwrap();
    assert!(file.contains("server.js") && file.contains("TOKEN"));
    assert!(!file.contains("hunter2"));
    let mut own = load();
    assert_eq!(secrets(&own), pairs(&[("TOKEN", "hunter2")]));
    assert_eq!(own.wanted()[0].allowance, Allowance::Given);
    own.switch("My notes", false);
    assert_eq!(load().wanted()[0].allowance, Allowance::Off);
    own.remove("My notes").unwrap();
    assert!(load().wanted().is_empty());
    assert!(keys.read("mcp/My notes/TOKEN").unwrap().is_none());
}

#[test]
fn a_change_keeps_the_keys_that_were_left_alone() {
    let keys = MemoryKeys::default();
    let mut own = OwnServers::load(None, Arc::new(keys.clone()));
    let first = [("A", Some("1")), ("B", Some("2")), ("C", Some("3"))];
    own.save(draft(None, "notes", &first)).unwrap();
    let changed = [("A", None), ("B", Some("4"))];
    own.save(draft(Some("notes"), "Notes", &changed)).unwrap();
    assert_eq!(secrets(&own), pairs(&[("A", "1"), ("B", "4")]));
    assert_eq!(own.wanted().len(), 1);
    for gone in ["mcp/notes/A", "mcp/notes/C", "mcp/Notes/C"] {
        assert!(keys.read(gone).unwrap().is_none(), "{gone}");
    }
    let twice = own.save(draft(None, "NOTES", &[]));
    assert!(twice.unwrap_err().contains("already"));
}

#[test]
fn a_pasted_text_adds_all_its_servers() {
    let mut own = OwnServers::load(None, Arc::new(MemoryKeys::default()));
    let mut pasted = draft(None, "", &[]);
    pasted.place = McpPlace::Program(
        r#""a": {"command": "x", "env": {"K": "v"}}, "b": {"url": "https://b"}"#.into(),
    );
    assert_eq!(own.save(pasted).unwrap(), ["a", "b"]);
    assert_eq!(secrets(&own), pairs(&[("K", "v")]));
}
