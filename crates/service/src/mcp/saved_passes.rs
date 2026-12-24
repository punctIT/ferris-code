use std::sync::Arc;

use agent::mcp::{PassKeeper, mark_of};
use agent::provider::Key;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use crate::storage::Keys;
use crate::storage::log;

const PART: usize = 1000;
const MOST_PARTS: usize = 40;
const LENGTH_OF_A_MARK: usize = 16;

pub struct SafePasses(pub Arc<dyn Keys>);

fn place(server: &str, part: usize) -> String {
    let host = server.split('/').nth(2).unwrap_or_default();
    let mark = &mark_of(server)[..LENGTH_OF_A_MARK];
    format!("mcp-sign-in/{host}/{mark}/{part}")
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
    fn read_parts(&self, server: &str) -> Result<Option<String>, String> {
        let part = |number| self.0.read(&place(server, number));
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

    fn keep_parts(&self, server: &str, pass: &str) -> Result<(), String> {
        let parts = parts(pass);
        if parts.len() > MOST_PARTS {
            return Err("it is too long".into());
        }
        for (i, part) in parts.iter().enumerate() {
            self.0.save(&place(server, i + 1), part)?;
        }
        let count = Key::new(&parts.len().to_string());
        self.0.save(&place(server, 0), &count)?;
        self.forget_from(server, parts.len() + 1)
    }

    fn forget_from(&self, server: &str, first: usize) -> Result<(), String> {
        for number in first..=MOST_PARTS {
            let place = place(server, number);
            if self.0.read(&place)?.is_none() {
                break;
            }
            self.0.forget(&place)?;
        }
        Ok(())
    }
}

impl PassKeeper for SafePasses {
    fn read(&self, server: &str) -> Option<String> {
        self.read_parts(server).unwrap_or_else(|err| {
            log::line(&format!("A sign-in can't be read: {err}"));
            None
        })
    }

    fn keep(&self, server: &str, pass: &str) {
        if let Err(err) = self.keep_parts(server, pass) {
            log::line(&format!("A sign-in can't be stored: {err}"));
            self.forget(server);
        }
    }

    fn forget(&self, server: &str) {
        if let Err(err) = self.forget_from(server, 0) {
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
        let passes = SafePasses(Arc::new(keys.clone()));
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
        assert!(place(server, 1).starts_with("mcp-sign-in/mcp.example.com/"));
        passes.keep(server, "short");
        assert_eq!(passes.read(server).as_deref(), Some("short"));
        assert!(keys.read(&place(server, 2)).unwrap().is_none());
        passes.forget(server);
        assert_eq!(passes.read(server), None);
        assert!(keys.read(&place(server, 1)).unwrap().is_none());
    }
}
