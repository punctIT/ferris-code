use agent::provider::Key;
use keyring::{Entry, Error};

const APP: &str = "rust-code";

pub trait Keys: Send + Sync {
    fn read(&self, name: &str) -> Result<Option<Key>, String>;
    fn save(&self, name: &str, key: &Key) -> Result<(), String>;
    fn forget(&self, name: &str) -> Result<(), String>;
}

pub struct SystemKeys;

fn entry(name: &str) -> Result<Entry, String> {
    Entry::new(APP, name).map_err(|err| err.to_string())
}

impl Keys for SystemKeys {
    fn read(&self, name: &str) -> Result<Option<Key>, String> {
        match entry(name)?.get_password() {
            Ok(key) => Ok(Some(Key::new(&key))),
            Err(Error::NoEntry) => Ok(None),
            Err(Error::BadEncoding(_) | Error::BadDataFormat(..)) => {
                Err("the saved key can't be read".into())
            }
            Err(err) => Err(err.to_string()),
        }
    }

    fn save(&self, name: &str, key: &Key) -> Result<(), String> {
        let saved = entry(name)?.set_password(key.reveal());
        saved.map_err(|err| err.to_string())
    }

    fn forget(&self, name: &str) -> Result<(), String> {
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
