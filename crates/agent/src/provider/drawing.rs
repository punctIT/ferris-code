use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::pictures::Seen;
use crate::provider::{Failure, Usage};

const NOTHING_CAME: &str = "The model sent no picture. Say it in other words, or try another one.";

#[derive(Debug, Clone, Copy)]
pub struct Wish<'a> {
    pub model: &'a str,
    pub words: &'a str,
    pub pictures: &'a [Seen],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Drawing {
    pub pictures: Vec<Vec<u8>>,
    pub words: String,
    pub usage: Option<Usage>,
}

impl Drawing {
    pub(in crate::provider) fn read(body: &[u8]) -> Result<Self, Failure> {
        let answer: Value = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
        let made = answer["data"].as_array().into_iter().flatten();
        let made = made.filter_map(|one| decoded(&one["b64_json"]));
        let spent = &answer["usage"];
        let tokens = |names: [&str; 2]| names.iter().find_map(|name| spent[*name].as_u64());
        Self {
            pictures: made.collect(),
            words: String::new(),
            usage: usage(
                tokens(["input_tokens", "prompt_tokens"]),
                tokens(["output_tokens", "completion_tokens"]),
            ),
        }
        .checked()
    }

    pub(in crate::provider) fn checked(self) -> Result<Self, Failure> {
        if !self.pictures.is_empty() {
            return Ok(self);
        }
        let said = Some(self.words.trim()).filter(|said| !said.is_empty());
        Err(Failure::refused(200, said.unwrap_or(NOTHING_CAME)))
    }
}

pub(in crate::provider) fn decoded(data: &Value) -> Option<Vec<u8>> {
    STANDARD.decode(data.as_str()?).ok()
}

pub(in crate::provider) fn usage(sent: Option<u64>, answered: Option<u64>) -> Option<Usage> {
    let count = |tokens: Option<u64>| {
        let tokens = tokens.unwrap_or_default();
        u32::try_from(tokens).unwrap_or(u32::MAX)
    };
    (sent.is_some() || answered.is_some()).then(|| Usage {
        sent: count(sent),
        reused: 0,
        answered: count(answered),
    })
}
