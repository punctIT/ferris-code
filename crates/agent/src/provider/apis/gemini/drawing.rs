use reqwest::Client;
use serde_json::{Value, json};

use crate::provider::message::drawing::{Drawing, Wish, decoded, usage};
use crate::provider::transport::http;
use crate::provider::{Endpoint, Failure};

const REVISION: &str = "2026-05-20";

pub(in crate::provider) async fn draw(
    http: &Client,
    endpoint: &Endpoint,
    wish: Wish<'_>,
) -> Result<Drawing, Failure> {
    let request = http.post(endpoint.url("interactions"));
    let mut request = request.header("api-revision", REVISION).json(&asked(wish));
    if let Some(key) = &endpoint.key {
        request = request.header("x-goog-api-key", key.reveal());
    }
    read(&http::body(request).await?)
}

fn asked(wish: Wish<'_>) -> Value {
    let mut input = vec![json!({ "type": "text", "text": wish.words })];
    input.extend(wish.pictures.iter().map(
        |picture| json!({ "type": "image", "mime_type": picture.kind, "data": picture.data }),
    ));
    json!({ "model": wish.model, "input": input, "store": false })
}

fn read(body: &[u8]) -> Result<Drawing, Failure> {
    let answer: Value = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let steps = answer["steps"].as_array().into_iter().flatten();
    let said = steps.filter(|step| step["type"] == "model_output");
    let parts = said.filter_map(|step| step["content"].as_array()).flatten();
    let spent = &answer["usage"];
    let mut drawing = Drawing {
        usage: usage(
            spent["total_input_tokens"].as_u64(),
            spent["total_output_tokens"].as_u64(),
        ),
        ..Drawing::default()
    };
    for part in parts {
        if part["type"] == "image" {
            drawing.pictures.extend(decoded(&part["data"]));
        } else if let Some(text) = part["text"].as_str() {
            drawing.words += text;
        }
    }
    drawing.checked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::Seen;

    #[test]
    fn the_words_come_before_the_pictures_they_talk_about() {
        let seen = [Seen {
            kind: "image/png",
            data: "AAEC".into(),
        }];
        let asked = asked(Wish {
            model: "gemini-nano-banana-3",
            words: "Make it blue",
            pictures: &seen,
        });
        let expected = json!({
            "model": "gemini-nano-banana-3",
            "input": [
                { "type": "text", "text": "Make it blue" },
                { "type": "image", "mime_type": "image/png", "data": "AAEC" },
            ],
            "store": false,
        });
        assert_eq!(asked, expected);
    }

    #[test]
    fn pictures_and_words_are_found_in_the_steps() {
        let output = |content: Value| {
            let steps = json!([
                { "type": "thought", "content": [{ "type": "text", "text": "Hm" }] },
                { "type": "model_output", "content": content },
            ]);
            let usage = json!({ "total_input_tokens": 9, "total_output_tokens": 1290 });
            let whole = json!({ "status": "completed", "steps": steps, "usage": usage });
            read(whole.to_string().as_bytes())
        };
        let made = output(json!([
            { "type": "text", "text": "Here it is" },
            { "type": "image", "mime_type": "image/png", "data": "AAEC" },
        ]));
        let made = made.unwrap();
        assert_eq!(made.pictures, [[0, 1, 2]]);
        assert_eq!(made.words, "Here it is");
        assert_eq!(
            made.usage.map(|usage| usage.sent + usage.answered),
            Some(1299)
        );

        let refused = output(json!([{ "type": "text", "text": "I can't draw that." }]));
        assert_eq!(refused, Err(Failure::Refused("I can't draw that.".into())));
    }
}
