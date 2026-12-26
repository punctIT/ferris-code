use std::time::Duration;

use reqwest::{Client, RequestBuilder, Url};
use serde::Deserialize;
use serde_json::Value;

const PATIENCE: Duration = Duration::from_secs(30);
const BIGGEST: usize = 1024 * 1024;
const LONGEST_WORDS: usize = 200;
const UNREACHABLE: &str = "The page where you sign in can't be reached. Try again.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    Refused { code: String, why: String },
    Unreachable,
}

impl Trouble {
    pub fn refused(why: &str) -> Self {
        Self::Refused {
            code: String::new(),
            why: why.into(),
        }
    }
}

impl From<Trouble> for String {
    fn from(trouble: Trouble) -> Self {
        match trouble {
            Trouble::Refused { why, .. } => format!("The site answered: {why}"),
            Trouble::Unreachable => UNREACHABLE.into(),
        }
    }
}

#[derive(Deserialize)]
pub struct Granted {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub expires_in: Option<Value>,
    pub scope: Option<String>,
}

impl Granted {
    pub fn seconds(&self) -> Option<u64> {
        let given = self.expires_in.as_ref()?;
        given.as_u64().or_else(|| given.as_str()?.parse().ok())
    }
}

pub struct Said {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Said {
    pub fn is_good(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn trouble(&self) -> Trouble {
        if self.status >= 500 || self.status == 429 {
            return Trouble::Unreachable;
        }
        let body: Value = serde_json::from_slice(&self.body).unwrap_or_default();
        let error = &body["error"];
        let code = first([error, &error["code"], &body["code"]]);
        let words = first([&body["error_description"], &error["message"], error]);
        let words = words.map(|words| words.chars().filter(|c| !c.is_control()));
        Trouble::Refused {
            code: code.unwrap_or_default().to_owned(),
            why: match words {
                Some(words) => words.take(LONGEST_WORDS).collect(),
                None => format!("error {}", self.status),
            },
        }
    }
}

fn first(known: [&Value; 3]) -> Option<&str> {
    known.into_iter().find_map(Value::as_str)
}

pub async fn hear(request: RequestBuilder) -> Result<Said, Trouble> {
    let listen = async {
        let mut response = request.send().await.ok()?;
        let status = response.status().as_u16();
        let mut body = Vec::new();
        while let Some(bytes) = response.chunk().await.ok()? {
            body.extend_from_slice(&bytes);
            if body.len() > BIGGEST {
                return None;
            }
        }
        Some(Said { status, body })
    };
    let said = tokio::time::timeout(PATIENCE, listen).await;
    said.ok().flatten().ok_or(Trouble::Unreachable)
}

pub fn form(http: &Client, address: &str, given: &[(&str, &str)]) -> RequestBuilder {
    let written = Url::parse_with_params("http://form", given);
    let written = written.ok().and_then(|url| url.query().map(str::to_owned));
    http.post(address)
        .header("content-type", "application/x-www-form-urlencoded")
        .header("accept", "application/json")
        .body(written.unwrap_or_default())
}
