use serde::Deserialize;
use serde_json::json;

use crate::project::files::TextFile;
use crate::provider::ToolSpec;
use crate::tools::action::report::Refusal;
use crate::tools::files::changing::matching::{closest, find};

pub const NAME: &str = "edit_file";

const MOST_NAMED: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EditFile {
    pub path: String,
    pub old_text: String,
    pub new_text: String,
    #[serde(default)]
    pub all: bool,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Replace text in a file you have read. old_text has to be in the file exactly once: copy it without the line numbers and include enough lines around it.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "old_text": { "type": "string" },
                "new_text": { "type": "string" },
                "all": { "type": "boolean", "description": "Replace every match" },
            },
            "required": ["path", "old_text", "new_text"],
        }),
    }
}

impl EditFile {
    pub fn change(&self, file: &TextFile) -> Result<String, Refusal> {
        let old = file.as_written_here(&self.old_text);
        let new = file.as_written_here(&self.new_text);
        if old.is_empty() {
            return Err("old_text is empty. Use write_file to fill a file.".into());
        }
        if old == new {
            return Err("old_text and new_text are the same.".into());
        }
        let exact = file.text.match_indices(&old).map(|(start, _)| start);
        let exact: Vec<usize> = exact.collect();
        match exact.len() {
            0 => self.nearly(&file.text, &old, &new),
            1 => Ok(file.text.replacen(&old, &new, 1)),
            _ if self.all => Ok(file.text.replace(&old, &new)),
            _ => Err(several(&file.text, &exact)),
        }
    }

    fn nearly(&self, text: &str, old: &str, new: &str) -> Result<String, Refusal> {
        let found = find(text, old, new);
        if found.is_empty() {
            return Err(Refusal {
                why: "old_text isn't in this file. Copy it exactly, without the line numbers."
                    .into(),
                shown: closest(text, old).map(|place| format!("The closest place:\n{place}")),
            });
        }
        if found.len() > 1 && !self.all {
            let starts: Vec<usize> = found.iter().map(|one| one.at.start).collect();
            return Err(several(text, &starts));
        }
        let mut text = text.to_owned();
        for one in found.into_iter().rev() {
            text.replace_range(one.at, &one.new);
        }
        Ok(text)
    }
}

fn several(text: &str, starts: &[usize]) -> Refusal {
    let mut lines: Vec<String> = Vec::new();
    let (mut line, mut before) = (1, 0);
    for start in starts.iter().take(MOST_NAMED) {
        line += text[before..*start].matches('\n').count();
        before = *start;
        lines.push(line.to_string());
    }
    let more = if starts.len() > MOST_NAMED { "…" } else { "" };
    let (times, lines) = (starts.len(), lines.join(", "));
    format!(
        "old_text is in this file {times} times (lines {lines}{more}). Include more lines around it, or set all."
    )
    .into()
}
