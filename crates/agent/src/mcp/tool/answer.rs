use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

const NEEDS_MORE: &str =
    "This tool asks for something in the middle of its work, and ferris-code can't give that yet.";
const NOTHING: &str = "[It answered with nothing]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub text: String,
    pub failed: bool,
    pub pictures: Vec<Vec<u8>>,
}

impl Answer {
    pub fn read(result: &Value) -> Self {
        if result["resultType"] == "input_required" {
            return Self {
                text: NEEDS_MORE.into(),
                failed: true,
                pictures: Vec::new(),
            };
        }
        let parts = || result["content"].as_array().into_iter().flatten();
        let pictures: Vec<Vec<u8>> = parts().filter_map(picture).collect();
        let parts: Vec<String> = parts().filter_map(part).collect();
        let structured = &result["structuredContent"];
        let text = match (parts.is_empty(), structured.is_null()) {
            (false, _) => parts.join("\n"),
            (true, false) => structured.to_string(),
            (true, true) if pictures.is_empty() => NOTHING.into(),
            (true, true) => String::new(),
        };
        Self {
            text,
            failed: result["isError"] == true,
            pictures,
        }
    }
}

fn picture(part: &Value) -> Option<Vec<u8>> {
    let data = part["data"].as_str().filter(|_| part["type"] == "image")?;
    STANDARD.decode(data).ok()
}

fn part(part: &Value) -> Option<String> {
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let kind = part["mimeType"].as_str().unwrap_or("unknown kind");
    match part["type"].as_str()? {
        "text" => text(&part["text"]),
        "audio" => Some(format!("[A sound ({kind}) that can't be played here]")),
        "resource_link" => {
            let name = part["title"].as_str().or(part["name"].as_str());
            let address = part["uri"].as_str()?;
            Some(format!("{}: {address}", name.unwrap_or("Link")))
        }
        "resource" => {
            let inside = &part["resource"];
            let address = inside["uri"].as_str().unwrap_or("a file");
            text(&inside["text"]).or_else(|| Some(format!("[{address} isn't text]")))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_kind_of_content_becomes_text() {
        let answer = Answer::read(&json!({
            "content": [
                { "type": "text", "text": "Two issues" },
                { "type": "image", "data": "AAAA", "mimeType": "image/png" },
                { "type": "resource_link", "uri": "file:///a.txt", "name": "a.txt" },
                { "type": "resource", "resource": { "uri": "file:///b.txt", "text": "b" } },
                { "type": "resource", "resource": { "uri": "file:///c.bin", "blob": "AA" } },
                { "type": "later" },
            ],
            "structuredContent": { "count": 2 },
        }));
        let expected = "Two issues\n\
            a.txt: file:///a.txt\nb\n[file:///c.bin isn't text]";
        assert_eq!((answer.text.as_str(), answer.failed), (expected, false));
        assert_eq!(answer.pictures, [[0, 0, 0]]);
    }

    #[test]
    fn an_error_and_a_bare_answer_are_known() {
        let failed = json!({ "content": [{ "type": "text", "text": "No" }], "isError": true });
        let failed = Answer::read(&failed);
        assert_eq!((failed.text.as_str(), failed.failed), ("No", true));
        let bare = Answer::read(&json!({ "content": [], "structuredContent": { "a": 1 } }));
        assert_eq!(bare.text, r#"{"a":1}"#);
        assert_eq!(Answer::read(&json!({})).text, NOTHING);
        assert!(Answer::read(&json!({ "resultType": "input_required" })).failed);
    }
}
