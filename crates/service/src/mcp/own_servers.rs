use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use agent::mcp::{Allowance, Definition, Place, Wanted};
use agent::provider::Key;
use common::{McpDraft, Origin};
use serde::{Deserialize, Serialize};

use crate::mcp::draft::{self, Written};
use crate::storage::log;
use crate::storage::{Keys, SavedFile};

const FILE: &str = "mcp-servers.toml";
const NOT_STORED: &str =
    "The key couldn't be stored safely, so the server wasn't saved. Try again.";

#[derive(Clone, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    servers: BTreeMap<String, Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(default)]
    on: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    command: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    secrets: Vec<String>,
}

pub struct OwnServers {
    file: SavedFile<Saved>,
    saved: Saved,
    keys: Arc<dyn Keys>,
    known: BTreeMap<String, BTreeMap<String, Key>>,
}

fn stored_as(server: &str, secret: &str) -> String {
    format!("mcp/{server}/{secret}")
}

impl OwnServers {
    pub fn load(data: Option<&Path>, keys: Arc<dyn Keys>) -> Self {
        let file = SavedFile::new(data, FILE);
        let saved: Saved = file.read();
        let mut known: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
        for (name, entry) in &saved.servers {
            for secret in &entry.secrets {
                match keys.read(&stored_as(name, secret)) {
                    Ok(Some(key)) => {
                        let of = known.entry(name.clone()).or_default();
                        of.insert(secret.clone(), key);
                    }
                    Ok(None) => {}
                    Err(err) => log::line(&format!("A key of {name} can't be read: {err}")),
                }
            }
        }
        Self {
            file,
            saved,
            keys,
            known,
        }
    }

    pub fn wanted(&self) -> Vec<Wanted> {
        let servers = self.saved.servers.iter();
        let wanted = servers.map(|(name, entry)| {
            let secrets = self.known.get(name).cloned().unwrap_or_default();
            let place = match (&entry.command, &entry.url) {
                (Some(command), _) => Place::Program {
                    command: command.clone(),
                    args: entry.args.clone(),
                    env: secrets,
                },
                (None, Some(url)) => Place::Address {
                    url: url.clone(),
                    headers: secrets,
                },
                (None, None) => Place::Wrong("It has no command and no link.".into()),
            };
            Wanted {
                definition: Definition {
                    name: name.clone(),
                    origin: Origin::Personal,
                    place,
                },
                allowance: if entry.on {
                    Allowance::Given
                } else {
                    Allowance::Off
                },
            }
        });
        wanted.collect()
    }

    pub fn save(&mut self, draft: McpDraft) -> Result<Vec<String>, String> {
        let old = draft.instead_of.as_deref();
        let (added, kept) = match draft::read(&draft)? {
            Written::Pasted(pasted) => (pasted, Vec::new()),
            Written::One { place, kept } => {
                let definition = Definition {
                    name: draft.name.clone(),
                    origin: Origin::Personal,
                    place,
                };
                (vec![definition], kept)
            }
        };
        let mut ready = Vec::new();
        for definition in added {
            let name = draft::name(&definition.name)?;
            let same = |known: &String| known.to_lowercase() == name.to_lowercase();
            let mut names = self.saved.servers.keys();
            if names.any(|known| same(known) && Some(known.as_str()) != old) {
                return Err(format!("You already have a server named {name}."));
            }
            ready.push((name, definition.place));
        }
        let before = old.and_then(|old| self.known.get(old).cloned());
        let before = before.unwrap_or_default();
        let on = old
            .and_then(|old| self.saved.servers.get(old))
            .is_none_or(|e| e.on);
        let mut names = Vec::new();
        for (name, place) in ready {
            let (mut entry, mut secrets) = match place {
                Place::Program { command, args, env } => {
                    let entry = Entry {
                        on,
                        command: Some(command),
                        args,
                        url: None,
                        secrets: Vec::new(),
                    };
                    (entry, env)
                }
                Place::Address { url, headers } => {
                    let entry = Entry {
                        on,
                        command: None,
                        args: Vec::new(),
                        url: Some(url),
                        secrets: Vec::new(),
                    };
                    (entry, headers)
                }
                Place::Wrong(why) => return Err(format!("{name}: {why}")),
            };
            for secret in &kept {
                if let Some(key) = before.get(secret) {
                    secrets.insert(secret.clone(), key.clone());
                }
            }
            for (secret, key) in &secrets {
                if let Err(err) = self.keys.save(&stored_as(&name, secret), key) {
                    log::line(&format!("A key of {name} can't be stored: {err}"));
                    return Err(NOT_STORED.into());
                }
            }
            entry.secrets = secrets.keys().cloned().collect();
            if let Some(old) = old {
                let still = |secret: &String| name == old && secrets.contains_key(secret);
                self.forget(old, still)?;
            }
            self.saved.servers.insert(name.clone(), entry);
            self.known.insert(name.clone(), secrets);
            names.push(name);
        }
        self.file.write(&self.saved);
        Ok(names)
    }

    fn forget(&mut self, name: &str, still: impl Fn(&String) -> bool) -> Result<(), String> {
        let Some(entry) = self.saved.servers.get(name) else {
            return Ok(());
        };
        for secret in entry.secrets.iter().filter(|secret| !still(secret)) {
            if let Err(err) = self.keys.forget(&stored_as(name, secret)) {
                log::line(&format!("A key of {name} can't be removed: {err}"));
                return Err("The saved key couldn't be removed. Try again.".into());
            }
        }
        self.saved.servers.remove(name);
        self.known.remove(name);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        let removed = self.forget(name, |_| false);
        self.file.write(&self.saved);
        removed
    }

    pub fn link_of(&self, name: &str) -> Option<String> {
        self.saved.servers.get(name)?.url.clone()
    }

    pub fn uses(&self, link: &str) -> bool {
        let mut servers = self.saved.servers.values();
        servers.any(|server| server.url.as_deref() == Some(link))
    }

    pub fn switch(&mut self, name: &str, on: bool) {
        if let Some(entry) = self.saved.servers.get_mut(name) {
            entry.on = on;
            self.file.write(&self.saved);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryKeys;
    use agent::fake::TestFolder;
    use common::{McpPlace, McpSecret};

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
}
