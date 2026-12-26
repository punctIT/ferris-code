use agent::provider::Key;
use common::data::OLD_NAME;
use keyring::{Entry, Error};

use crate::storage::safe;

const APP: &str = "ferris-code";

pub trait Keys: Send + Sync {
    fn read(&self, name: &str) -> Result<Option<Key>, String>;
    fn save(&self, name: &str, key: &Key) -> Result<(), String>;
    fn forget(&self, name: &str) -> Result<(), String>;
}

pub struct SystemKeys;

fn entry(name: &str) -> Result<Entry, String> {
    Entry::new(APP, name).map_err(|err| err.to_string())
}

fn bring_from_old_name(name: &str) -> Option<Key> {
    let old = Entry::new(OLD_NAME, name).ok()?;
    let key = old.get_password().ok()?;
    entry(name).ok()?.set_password(&key).ok()?;
    let _ = old.delete_credential();
    Some(Key::new(&key))
}

impl Keys for SystemKeys {
    fn read(&self, name: &str) -> Result<Option<Key>, String> {
        safe::open_to_read()?;
        match entry(name)?.get_password() {
            Ok(key) => Ok(Some(Key::new(&key))),
            Err(Error::NoEntry) => Ok(bring_from_old_name(name)),
            Err(Error::BadEncoding(_) | Error::BadDataFormat(..)) => {
                Err("the saved key can't be read".into())
            }
            Err(err) => Err(err.to_string()),
        }
    }

    fn save(&self, name: &str, key: &Key) -> Result<(), String> {
        safe::open_to_save()?;
        let saved = entry(name)?.set_password(key.reveal());
        saved.map_err(|err| err.to_string())
    }

    fn forget(&self, name: &str) -> Result<(), String> {
        safe::open_to_read()?;
        let _ = Entry::new(OLD_NAME, name).and_then(|old| old.delete_credential());
        match entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(err) => Err(err.to_string()),
        }
    }
}

#[cfg(test)]
pub use fake::MemoryKeys;

#[cfg(test)]
mod fake {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use super::{Key, Keys};

    #[derive(Clone, Default)]
    pub struct MemoryKeys(Arc<Mutex<HashMap<String, Key>>>);

    impl Keys for MemoryKeys {
        fn read(&self, name: &str) -> Result<Option<Key>, String> {
            Ok(self.0.lock().unwrap().get(name).cloned())
        }

        fn save(&self, name: &str, key: &Key) -> Result<(), String> {
            self.0.lock().unwrap().insert(name.into(), key.clone());
            Ok(())
        }

        fn forget(&self, name: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(name);
            Ok(())
        }
    }
}
