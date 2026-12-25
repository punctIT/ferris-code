use serde::Deserialize;

use crate::provider::apis::responses::models::{LEAST_WINDOW, efforts, sight, thinking};
use crate::provider::{Failure, RemoteModel};

const SHOWN: &str = "list";

#[derive(Deserialize)]
struct List {
    models: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    slug: String,
    display_name: Option<String>,
    visibility: Option<String>,
}

pub(super) fn read(body: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let shown = list.models.into_iter();
    let shown = shown.filter(|entry| entry.visibility.as_deref() == Some(SHOWN));
    let models = shown.map(|entry| RemoteModel {
        name: entry.display_name.filter(|name| !name.trim().is_empty()),
        context_window: Some(LEAST_WINDOW),
        longest_answer: None,
        thinking: thinking(&entry.slug),
        efforts: efforts(&entry.slug),
        sight: sight(&entry.slug),
        draws: false,
        id: entry.slug,
    });
    Ok(models.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_offers_only_what_it_lists_in_its_own_order() {
        let body = br#"{"models":[
            {"slug":"gpt-6.3-astra","display_name":"GPT-6.3 Astra","visibility":"list"},
            {"slug":"gpt-inside","display_name":"Inside","visibility":"hide"},
            {"slug":"gpt-5.5","display_name":"","visibility":"list","more":1}
        ]}"#;
        let models = read(body).unwrap();
        let known = models.iter().map(|m| (m.id.as_str(), m.name.as_deref()));
        let expected = [("gpt-6.3-astra", Some("GPT-6.3 Astra")), ("gpt-5.5", None)];
        assert_eq!(known.collect::<Vec<_>>(), expected);
        assert!(models.iter().all(|model| !model.draws));
        assert!(matches!(read(b"{\"data\":[]}"), Err(Failure::Refused(_))));
    }
}
