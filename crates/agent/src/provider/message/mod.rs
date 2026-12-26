pub(super) mod conversation_mark;
pub(super) mod drawing;
mod plain;
pub(super) mod shown_pictures;

use common::Picture;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(crate) use plain::without_calls;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum ChatMessage {
    System {
        content: String,
    },
    User {
        content: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pictures: Vec<Picture>,
    },
    Summary {
        content: String,
    },
    Report {
        content: String,
    },
    Assistant {
        content: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        calls: Vec<Call>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        original: Option<Original>,
    },
    Tool {
        call: String,
        content: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        failed: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pictures: Vec<Picture>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Original {
    pub model: String,
    pub follows: u64,
    pub blocks: Vec<Value>,
}

impl Original {
    pub fn of_words(model: &str, words: String) -> Self {
        Self {
            model: model.to_owned(),
            follows: 0,
            blocks: vec![json!({ "reasoning_content": words })],
        }
    }

    pub fn words(&self) -> Option<&str> {
        self.blocks.first()?.get("reasoning_content")?.as_str()
    }

    pub fn length_of_words(&self) -> usize {
        let words = |block: &Value| match block["type"].as_str() {
            None => block["reasoning_content"].as_str().map(str::len),
            Some("reasoning.text") => block["text"].as_str().map(str::len),
            Some("reasoning.summary") => block["summary"].as_str().map(str::len),
            Some(_) => None,
        };
        self.blocks.iter().filter_map(words).sum()
    }
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self::System {
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::User {
            content: content.into(),
            pictures: Vec::new(),
        }
    }

    pub fn report(content: impl Into<String>) -> Self {
        Self::Report {
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::Assistant {
            content: content.into(),
            calls: Vec::new(),
            original: None,
        }
    }

    pub fn content(&self) -> &str {
        match self {
            Self::System { content }
            | Self::User { content, .. }
            | Self::Summary { content }
            | Self::Report { content }
            | Self::Assistant { content, .. }
            | Self::Tool { content, .. } => content,
        }
    }

    pub fn pictures(&self) -> &[Picture] {
        match self {
            Self::User { pictures, .. } | Self::Tool { pictures, .. } => pictures,
            _ => &[],
        }
    }

    pub fn with_pictures(mut self, shown: Vec<Picture>) -> Self {
        if let Self::User { pictures, .. } | Self::Tool { pictures, .. } = &mut self {
            *pictures = shown;
        }
        self
    }

    pub fn original(&self) -> Option<&Original> {
        match self {
            Self::Assistant { original, .. } => original.as_ref(),
            _ => None,
        }
    }

    pub fn calls(&self) -> &[Call] {
        match self {
            Self::Assistant { calls, .. } => calls,
            _ => &[],
        }
    }
}

impl Call {
    pub fn input(&self) -> Option<Value> {
        let arguments = self.arguments.trim();
        let arguments = if arguments.is_empty() {
            "{}"
        } else {
            arguments
        };
        let input: Value = serde_json::from_str(arguments).ok()?;
        input.is_object().then_some(input)
    }

    pub(super) fn valid_input(&self) -> Value {
        self.input()
            .unwrap_or_else(|| Value::Object(<_>::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn talks_saved_before_there_were_tools_still_open() {
        let old = r#"{"role":"assistant","content":"Hello"}"#;
        let message: ChatMessage = serde_json::from_str(old).unwrap();
        assert_eq!(message, ChatMessage::assistant("Hello"));
        assert_eq!(serde_json::to_string(&message).unwrap(), old);
    }

    #[test]
    fn only_an_object_is_a_valid_input() {
        let call = |arguments: &str| Call {
            id: "1".into(),
            name: "read_file".into(),
            arguments: arguments.into(),
        };
        assert_eq!(call("").input(), Some(serde_json::json!({})));
        assert!(call(r#"{"path":"a"}"#).input().is_some());
        for wrong in ["{\"path\":", "[1]", "null", "\"a\""] {
            assert_eq!(call(wrong).input(), None);
            assert_eq!(call(wrong).valid_input(), serde_json::json!({}));
        }
    }
}
