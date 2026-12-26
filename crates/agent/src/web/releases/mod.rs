#[cfg(test)]
mod tests;
mod version;

use std::time::Duration;

use common::Release;
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use serde::Deserialize;

pub use version::is_newer;

const LATEST: &str = "https://api.github.com/repos/punctIT/ferris-code/releases/latest";
const PAGES: &str = "https://github.com/punctIT/ferris-code/releases";
const PATIENCE: Duration = Duration::from_secs(20);
const LONGEST_ANSWER: usize = 512 * 1024;
const LONGEST_NOTES: usize = 8_000;

#[derive(Debug, Clone)]
pub struct ReleaseSite(String);

impl Default for ReleaseSite {
    fn default() -> Self {
        Self(LATEST.into())
    }
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

impl ReleaseSite {
    #[cfg(any(test, feature = "fake-model"))]
    pub fn at(address: String) -> Self {
        Self(address)
    }

    pub async fn latest(&self) -> Result<Option<Release>, String> {
        let unreachable = |_| "GitHub can't be reached.".to_owned();
        let client = Client::builder()
            .user_agent("ferris-code")
            .redirect(Policy::limited(3))
            .timeout(PATIENCE)
            .build()
            .map_err(unreachable)?;
        let asked = client
            .get(&self.0)
            .header("accept", "application/vnd.github+json");
        let mut answer = asked.send().await.map_err(unreachable)?;
        match answer.status() {
            StatusCode::NOT_FOUND => return Ok(None),
            status if !status.is_success() => return Err(refusal(status)),
            _ => {}
        }
        let mut body = Vec::new();
        while let Some(piece) = answer.chunk().await.map_err(unreachable)? {
            body.extend_from_slice(&piece);
            if body.len() > LONGEST_ANSWER {
                return Err(unusable());
            }
        }
        read(&body)
    }
}

fn refusal(status: StatusCode) -> String {
    match status.as_u16() {
        403 | 429 => "GitHub wants fewer questions for now.".into(),
        number => format!("GitHub gave an unexpected answer ({number})."),
    }
}

fn unusable() -> String {
    "GitHub gave an answer that can't be used.".into()
}

fn read(body: &[u8]) -> Result<Option<Release>, String> {
    let answer: Answer = serde_json::from_slice(body).map_err(|_| unusable())?;
    if answer.draft || answer.prerelease {
        return Ok(None);
    }
    let is_ours = answer.html_url.starts_with(&format!("{PAGES}/"));
    let page = if is_ours { &answer.html_url } else { PAGES };
    let notes = answer.body.unwrap_or_default();
    Ok(Some(Release {
        version: version::plain(&answer.tag_name).to_owned(),
        notes: shortened(notes.trim()),
        page: page.to_owned(),
    }))
}

fn shortened(notes: &str) -> String {
    if notes.len() <= LONGEST_NOTES {
        return notes.to_owned();
    }
    let kept = &notes[..notes.floor_char_boundary(LONGEST_NOTES)];
    let whole_lines = kept.rfind('\n').map_or(kept, |end| &kept[..end]);
    format!("{}\n\n…", whole_lines.trim_end())
}
