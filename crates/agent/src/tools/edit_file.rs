use serde::Deserialize;
use serde_json::json;

use crate::files::TextFile;
use crate::provider::ToolSpec;

pub const NAME: &str = "edit_file";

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
    pub fn change(&self, file: &TextFile) -> Result<String, String> {
        let old = file.as_written_here(&self.old_text);
        let new = file.as_written_here(&self.new_text);
        if old.is_empty() {
            return Err("old_text is empty. Use write_file to fill a file.".into());
        }
        if old == new {
            return Err("old_text and new_text are the same.".into());
        }
        match file.text.matches(&old).count() {
            0 => Err(
                "old_text isn't in this file. Copy it exactly as it is, without the line numbers."
                    .into(),
            ),
            1 => Ok(file.text.replacen(&old, &new, 1)),
            _ if self.all => Ok(file.text.replace(&old, &new)),
            found => Err(format!(
                "old_text is in this file {found} times. Include more lines around it, or set all."
            )),
        }
    }
}
