#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use agent::provider::Key;
use agent::web::Engine;
use common::{SearchEngine, SearchEngineInfo, SearchInfo, SearchUpdate, key_hint};
use serde::{Deserialize, Serialize};

use crate::storage::log;
use crate::storage::{Keys, SavedFile};

const FILE: &str = "search.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    on: bool,
    engine: SearchEngine,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            on: true,
            engine: SearchEngine::default(),
        }
    }
}

pub struct Search {
    file: SavedFile<Saved>,
    saved: Saved,
    keys: Arc<dyn Keys>,
    known: HashMap<SearchEngine, Key>,
}

fn stored_as(engine: SearchEngine) -> &'static str {
    match engine {
        SearchEngine::Exa => "search/exa",
        SearchEngine::Tavily => "search/tavily",
        SearchEngine::Brave => "search/brave",
    }
}

fn about(engine: SearchEngine) -> &'static str {
    match engine {
        SearchEngine::Exa => "Works without a key, with a limit. A key of yours raises it.",
        SearchEngine::Tavily => "Needs a key. The free plan has a number of searches every month.",
        SearchEngine::Brave => "Needs a key. Brave has an index of its own.",
    }
}

fn key_page(engine: SearchEngine) -> &'static str {
    match engine {
        SearchEngine::Exa => "https://dashboard.exa.ai/api-keys",
        SearchEngine::Tavily => "https://app.tavily.com",
        SearchEngine::Brave => "https://api-dashboard.search.brave.com",
    }
}

impl Search {
    pub fn load(data: Option<&Path>, keys: Arc<dyn Keys>) -> Self {
        let file = SavedFile::new(data, FILE);
        let saved = file.read();
        let read = |engine| match keys.read(stored_as(engine)) {
            Ok(key) => Some((engine, key?)),
            Err(err) => {
                log::line(&format!("A search key can't be read: {err}"));
                None
            }
        };
        let known = SearchEngine::ALL.into_iter().filter_map(read).collect();
        Self {
            file,
            saved,
            keys,
            known,
        }
    }

    pub fn engine(&self) -> Option<Engine> {
        let key = self.known.get(&self.saved.engine).cloned();
        Engine::new(self.saved.engine, key).filter(|_| self.saved.on)
    }

    pub fn info(&self) -> SearchInfo {
        let engines = SearchEngine::ALL
            .into_iter()
            .map(|engine| SearchEngineInfo {
                engine,
                about: about(engine).into(),
                key_hint: self.known.get(&engine).map(|key| key_hint(key.reveal())),
                key_page: key_page(engine).into(),
            });
        SearchInfo {
            on: self.saved.on,
            engine: self.saved.engine,
            engines: engines.collect(),
        }
    }

    pub fn update(&mut self, update: SearchUpdate) -> Result<(), String> {
        self.saved = Saved {
            on: update.on,
            engine: update.engine,
        };
        self.file.write(&self.saved);
        let key = update.api_key.map(|key| Key::new(&key));
        let Some(key) = key.filter(|key| !key.reveal().is_empty()) else {
            return Ok(());
        };
        let stored = self.keys.save(stored_as(update.engine), &key);
        self.known.insert(update.engine, key);
        stored.map_err(|err| {
            log::line(&format!("A search key can't be stored: {err}"));
            "The key works now, but it couldn't be stored safely. You'll have to add it again next time.".into()
        })
    }

    pub fn forget_key(&mut self, engine: SearchEngine) -> Result<(), String> {
        self.keys.forget(stored_as(engine)).map_err(|err| {
            log::line(&format!("A search key can't be removed: {err}"));
            "The key couldn't be removed. Try again."
        })?;
        self.known.remove(&engine);
        Ok(())
    }
}
