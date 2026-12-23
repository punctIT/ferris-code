use common::SearchEngine;
use reqwest::header::{ACCEPT, HeaderValue};
use reqwest::{Client, RequestBuilder, Url};
use serde_json::json;

use crate::provider::Key;
use crate::web::search::Engine;

pub(super) const FREE_TOOL: &str = "web_search_exa";

impl Engine {
    pub(super) fn request(&self, client: &Client, words: &str, most: usize) -> RequestBuilder {
        match (self.kind, &self.key) {
            (SearchEngine::Exa, None) => {
                let input = json!({ "query": words, "objective": words, "numResults": most });
                let request = json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "tools/call",
                    "params": { "name": FREE_TOOL, "arguments": input },
                });
                let kinds = "application/json, text/event-stream";
                let post = client.post(&self.place).header(ACCEPT, kinds);
                post.json(&request)
            }
            (SearchEngine::Exa, Some(key)) => {
                let contents = json!({ "highlights": true });
                let post = client.post(&self.place).header("x-api-key", hidden(key));
                post.json(&json!({ "query": words, "numResults": most, "contents": contents }))
            }
            (SearchEngine::Tavily, key) => {
                let key = key.as_ref().map_or("", Key::reveal);
                let post = client.post(&self.place).bearer_auth(key);
                post.json(&json!({ "query": words, "max_results": most }))
            }
            (SearchEngine::Brave, key) => {
                let count = most.to_string();
                let asked = [
                    ("q", words),
                    ("count", &count),
                    ("text_decorations", "false"),
                ];
                let place = Url::parse_with_params(&self.place, asked);
                let place = place.map_or_else(|_| self.place.clone(), String::from);
                let get = client.get(place).header(ACCEPT, "application/json");
                match key {
                    Some(key) => get.header("x-subscription-token", hidden(key)),
                    None => get,
                }
            }
        }
    }
}

fn hidden(key: &Key) -> HeaderValue {
    let value = HeaderValue::from_str(key.reveal());
    let mut value = value.unwrap_or(HeaderValue::from_static(""));
    value.set_sensitive(true);
    value
}
