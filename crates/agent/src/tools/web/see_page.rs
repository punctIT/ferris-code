use common::{PageSeen, Picture, ToolOutput};
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;
use crate::tools::Report;
use crate::tools::action::report::count;
use crate::tools::web::read_web_page::WHOSE;
use crate::web::Page;

pub const NAME: &str = "see_page";

const MOST: usize = 16_000;
const MOST_SHOWN: usize = 60;
const WITH_PICTURE: &str = "The picture is what the user sees now.\n";

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SeePage {
    pub picture: Option<bool>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "See the page in the panel as text. What can be pressed has a [number]."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "picture": { "type": "boolean", "description": "Costly: only when the looks matter" },
            },
        }),
    }
}

pub fn share_of(most_bytes: usize) -> u32 {
    let most = (most_bytes / 5 * 4).min(MOST);
    u32::try_from(most).unwrap_or(u32::MAX)
}

pub fn report(page: &Page, seen: &PageSeen, picture: Option<Result<Picture, String>>) -> Report {
    let mut content = format!("Address: {}\n", page.address);
    if let Some(title) = &page.title {
        content += &format!("Title: {title}\n");
    }
    content += WHOSE;
    content += "\n\n";
    if seen.above > 0 {
        let above = count(seen.above as usize, "line", "lines");
        content += &format!("[{above} above: scroll up]\n");
    }
    if page.lines.is_empty() {
        content += "[There is no text here]";
    }
    content += &page.lines.join("\n");
    if seen.goes_on {
        content += "\n[It goes on: scroll down]";
    }
    let text = Report {
        content,
        failed: false,
        note: Some(count(page.lines.len(), "line", "lines")),
        output: ToolOutput::Text(page.lines.iter().take(MOST_SHOWN).cloned().collect()),
        pictures: Vec::new(),
    };
    match picture {
        Some(Ok(picture)) => Report {
            content: format!("{WITH_PICTURE}{}", text.content),
            ..Report::picture(picture)
        },
        Some(Err(why)) => Report {
            content: format!("There is no picture: {why}\n{}", text.content),
            ..text
        },
        None => text,
    }
}
