use reqwest::Client;
use serde_json::{Value, json};

use crate::provider::message::drawing::{Drawing, Wish};
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Endpoint, Failure};

const NEW: &str = "images/generations";
const FROM_OTHERS: &str = "images/edits";

pub(in crate::provider) async fn draw(
    http: &Client,
    endpoint: &Endpoint,
    wish: Wish<'_>,
) -> Result<Drawing, Failure> {
    let (path, body) = asked(wish);
    let request = http.post(endpoint.url(path)).json(&body);
    Drawing::read(&http::body(with_key(request, endpoint)).await?)
}

fn asked(wish: Wish<'_>) -> (&'static str, Value) {
    let mut body = json!({ "model": wish.model, "prompt": wish.words });
    if wish.pictures.is_empty() {
        return (NEW, body);
    }
    let pictures = wish.pictures.iter();
    let pictures = pictures.map(|picture| json!({ "image_url": picture.as_address() }));
    body["images"] = pictures.collect();
    (FROM_OTHERS, body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::Seen;

    #[test]
    fn a_picture_is_changed_at_another_address_than_a_new_one_is_made() {
        let seen = [Seen {
            kind: "image/jpeg",
            data: "AAEC".into(),
        }];
        let wish = Wish {
            model: "gpt-image-2",
            words: "A crab",
            pictures: &[],
        };
        let new = json!({ "model": "gpt-image-2", "prompt": "A crab" });
        assert_eq!(asked(wish), (NEW, new));
        let (path, body) = asked(Wish {
            pictures: &seen,
            ..wish
        });
        assert_eq!(path, FROM_OTHERS);
        let address = "data:image/jpeg;base64,AAEC";
        assert_eq!(body["images"], json!([{ "image_url": address }]));
    }
}
