use std::sync::Arc;

use agent::provider::Key;
use agent::sign_in::PassKeeper;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use crate::storage::Keys;
use crate::storage::log;

const PART: usize = 1000;
const MOST_PARTS: usize = 40;

pub struct SafePasses {
    keys: Arc<dyn Keys>,
    place: fn(&str) -> String,
}

fn parts(text: &str) -> Vec<Key> {
    let written = BASE64_STANDARD.encode(text);
    let parts = written.as_bytes().chunks(PART);
    let parts = parts.map(|part| Key::new(&String::from_utf8_lossy(part)));
    parts.collect()
}

fn joined(written: &str) -> Option<String> {
    String::from_utf8(BASE64_STANDARD.decode(written).ok()?).ok()
}

impl SafePasses {
    pub fn new(keys: Arc<dyn Keys>, place: fn(&str) -> String) -> Self {
        Self { keys, place }
    }

    fn place(&self, name: &str, part: usize) -> String {
        format!("{}/{part}", (self.place)(name))
    }

    fn read_parts(&self, name: &str) -> Result<Option<String>, String> {
        let part = |number| self.keys.read(&self.place(name, number));
        let Some(count) = part(0)? else {
            return Ok(None);
        };
        let count: usize = count.reveal().parse().unwrap_or(0);
        let mut text = String::new();
        for number in 1..=count.min(MOST_PARTS) {
            match part(number)? {
                Some(part) => text += part.reveal(),
                None => return Ok(None),
            }
        }
        Ok(joined(&text))
    }

    fn keep_parts(&self, name: &str, pass: &str) -> Result<(), String> {
        let parts = parts(pass);
        if parts.len() > MOST_PARTS {
            return Err("it is too long".into());
        }
        for (i, part) in parts.iter().enumerate() {
            self.keys.save(&self.place(name, i + 1), part)?;
        }
        let count = Key::new(&parts.len().to_string());
        self.keys.save(&self.place(name, 0), &count)?;
        self.forget_from(name, parts.len() + 1)
    }

    fn forget_from(&self, name: &str, first: usize) -> Result<(), String> {
        for number in first..=MOST_PARTS {
            let place = self.place(name, number);
            if self.keys.read(&place)?.is_none() {
                break;
            }
            self.keys.forget(&place)?;
        }
        Ok(())
    }
}

impl PassKeeper for SafePasses {
    fn read(&self, name: &str) -> Option<String> {
        self.read_parts(name).unwrap_or_else(|err| {
            log::line(&format!("A sign-in can't be read: {err}"));
            None
        })
    }

    fn keep(&self, name: &str, pass: &str) {
        if let Err(err) = self.keep_parts(name, pass) {
            log::line(&format!("A sign-in can't be stored: {err}"));
            self.forget(name);
        }
    }

    fn forget(&self, name: &str) {
        if let Err(err) = self.forget_from(name, 0) {
            log::line(&format!("A sign-in can't be removed: {err}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryKeys;

    #[test]
    fn a_long_pass_is_kept_in_parts_and_leaves_nothing_behind() {
        let keys = MemoryKeys::default();
        let passes = SafePasses::new(Arc::new(keys.clone()), |name| format!("passes/{name}"));
        let server = "https://mcp.example.com/a";
        assert_eq!(passes.read(server), None);
        let long = "șa {\"a\": 1}".repeat(400);
        passes.keep(server, &long);
        assert_eq!(passes.read(server).as_deref(), Some(long.as_str()));
        for space in 990..1010 {
            let spaced = format!("{}  {}", "a".repeat(space), "b".repeat(1000));
            passes.keep(server, &spaced);
            assert_eq!(passes.read(server), Some(spaced));
        }
        assert_eq!(passes.read("https://mcp.example.com/b"), None);
        passes.keep(server, "short");
        assert_eq!(passes.read(server).as_deref(), Some("short"));
        assert!(keys.read(&passes.place(server, 2)).unwrap().is_none());
        passes.forget(server);
        assert_eq!(passes.read(server), None);
        assert!(keys.read(&passes.place(server, 1)).unwrap().is_none());
    }
}
