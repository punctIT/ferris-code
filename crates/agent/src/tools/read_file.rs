use std::fs::{self, File};
use std::io::Read;

use common::ToolOutput;
use serde::Deserialize;
use serde_json::json;

use crate::files::Fingerprint;
use crate::provider::ToolSpec;
use crate::tools::{Report, Scene, clip, count};

pub const NAME: &str = "read_file";

const BIGGEST_FILE: u64 = 20 * 1024 * 1024;
const LONGEST_LINE: usize = 1000;
const MOST_LINES: usize = 1500;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReadFile {
    pub path: String,
    pub from_line: Option<usize>,
    pub lines: Option<usize>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Read a text file. Each line comes with its number. Long files come in parts: read only the part you need.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "from_line": { "type": "integer", "minimum": 1 },
                "lines": { "type": "integer", "minimum": 1, "description": "How many lines to read" },
            },
            "required": ["path"],
        }),
    }
}

impl ReadFile {
    pub fn run(&self, scene: &Scene<'_>) -> Result<Report, String> {
        let about = fs::metadata(scene.path).map_err(|_| "This file doesn't exist.")?;
        if about.is_dir() {
            return Err("This is a folder. Use list_files.".into());
        }
        if !about.is_file() || about.len() > BIGGEST_FILE {
            return Err("This file is too big to read. Use search.".into());
        }
        let mut bytes = Vec::new();
        File::open(scene.path)
            .and_then(|file| file.take(BIGGEST_FILE).read_to_end(&mut bytes))
            .map_err(|err| format!("This file can't be read: {err}."))?;
        if bytes.contains(&0) {
            return Err("This is not a text file.".into());
        }
        scene.seen.saw(scene.path, Fingerprint::of(&bytes));
        let text = String::from_utf8_lossy(&bytes);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let all = text.lines().count();
        if all == 0 {
            return Ok(Report {
                content: "[The file is empty]".into(),
                failed: false,
                note: Some("Empty".into()),
                output: ToolOutput::None,
            });
        }
        let first = self.from_line.unwrap_or(1).max(1);
        if first > all {
            return Err(format!(
                "The file has only {}.",
                count(all, "line", "lines")
            ));
        }
        let most = self.lines.unwrap_or(MOST_LINES).clamp(1, MOST_LINES);
        let mut content = String::new();
        let mut last = first - 1;
        for (i, line) in text.lines().enumerate().skip(first - 1).take(most) {
            let line = format!("{}\t{}\n", i + 1, clip(line, LONGEST_LINE));
            if content.len() + line.len() > scene.most_bytes && !content.is_empty() {
                break;
            }
            content += &line;
            last = i + 1;
        }
        content.pop();
        let whole = first == 1 && last == all;
        if last < all {
            content += &format!(
                "\n[Lines {first}-{last} of {all}; go on with from_line {}]",
                last + 1
            );
        }
        Ok(Report {
            content,
            failed: false,
            note: Some(if whole {
                count(all, "line", "lines")
            } else {
                format!("lines {first}–{last} of {all}")
            }),
            output: ToolOutput::None,
        })
    }
}
