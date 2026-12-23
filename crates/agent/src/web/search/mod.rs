mod answers;
mod request;

use std::time::Duration;

use common::SearchEngine;
use reqwest::{Client, StatusCode};

use crate::provider::Key;
use crate::web::search::answers::read;

const PATIENCE: Duration = Duration::from_secs(30);
const WHERE: &str = "in Settings, on the Web search page";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub title: String,
    pub address: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Engine {
    kind: SearchEngine,
    key: Option<Key>,
    place: String,
}

impl Engine {
    pub fn new(kind: SearchEngine, key: Option<Key>) -> Option<Self> {
        let place = match kind {
            SearchEngine::Exa if key.is_none() => "https://mcp.exa.ai/mcp",
            SearchEngine::Exa => "https://api.exa.ai/search",
            SearchEngine::Tavily => "https://api.tavily.com/search",
            SearchEngine::Brave => "https://api.search.brave.com/res/v1/web/search",
        };
        let usable = key.is_some() || !kind.needs_key();
        usable.then(|| Self {
            kind,
            key,
            place: place.into(),
        })
    }

    #[cfg(any(test, feature = "fake-model"))]
    pub fn moved_to(self, place: String) -> Self {
        Self { place, ..self }
    }

    pub fn name(&self) -> &'static str {
        self.kind.name()
    }

    pub async fn find(&self, words: &str, most: usize) -> Result<Vec<Found>, String> {
        let client = Client::builder()
            .user_agent(concat!("ferris-code/", env!("CARGO_PKG_VERSION")))
            .timeout(PATIENCE)
            .build()
            .map_err(|_| "The web can't be searched here.")?;
        let answer = self.request(&client, words, most).send().await;
        let answer = answer.map_err(|err| self.trouble(&err))?;
        if !answer.status().is_success() {
            return Err(self.refusal(answer.status()));
        }
        let body = answer.text().await.map_err(|err| self.trouble(&err))?;
        let found = read(self.kind, self.key.is_some(), &body);
        found.map_err(|why| format!("{} gave an answer I can't use: {why}", self.name()))
    }

    fn trouble(&self, err: &reqwest::Error) -> String {
        if err.is_timeout() {
            format!("{} didn't answer in time.", self.name())
        } else {
            format!("{} can't be reached.", self.name())
        }
    }

    fn refusal(&self, status: StatusCode) -> String {
        let (name, number) = (self.name(), status.as_u16());
        match number {
            401 | 403 if self.key.is_some() => {
                format!("{name} doesn't accept the saved key. The user can change it {WHERE}.")
            }
            402 | 432 | 433 => {
                format!("The searches of this {name} account are used up ({number}).")
            }
            429 if self.key.is_none() => format!(
                "The free searches are used up for now. They come back later, or the user can add a key {WHERE}."
            ),
            429 => format!("{name} wants fewer searches for now ({number})."),
            500..=599 => format!("{name} has problems right now ({number})."),
            _ => format!("{name} gave an unexpected answer ({number})."),
        }
    }
}

#[cfg(test)]
mod tests;
