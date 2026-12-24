use reqwest::Client;
use serde_json::{Value, json};

use crate::provider::message::drawing::{Drawing, Wish};
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Endpoint, Failure};

pub(in crate::provider) async fn draw(
    http: &Client,
    endpoint: &Endpoint,
    wish: Wish<'_>,
) -> Result<Drawing, Failure> {
    let request = http.post(endpoint.url("images")).json(&asked(wish));
    Drawing::read(&http::body(with_key(request, endpoint)).await?)
}

fn asked(wish: Wish<'_>) -> Value {
    let mut body = json!({ "model": wish.model, "prompt": wish.words });
    if !wish.pictures.is_empty() {
        let pictures = wish.pictures.iter().map(|picture| {
            let address = json!({ "url": picture.as_address() });
            json!({ "type": "image_url", "image_url": address })
        });
        body["input_references"] = pictures.collect();
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::Seen;

    #[test]
    fn earlier_pictures_go_along_only_when_there_are_some() {
        let seen = [Seen {
            kind: "image/png",
            data: "AAEC".into(),
        }];
        let wish = Wish {
            model: "google/gemini-3-pro-image",
            words: "A crab",
            pictures: &[],
        };
        assert!(asked(wish)["input_references"].is_null());
        let body = asked(Wish {
            pictures: &seen,
            ..wish
        });
        let address = &body["input_references"][0]["image_url"]["url"];
        assert_eq!(address, "data:image/png;base64,AAEC");
    }
}
