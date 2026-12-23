use std::fs::{self, File};
use std::io::Read;

use common::{FileKind, ToolOutput, is_picture};
use serde::Deserialize;
use serde_json::json;

use crate::project::documents;
use crate::project::files::Fingerprint;
use crate::provider::ToolSpec;
use crate::tools::action::report::{count, numbered};
use crate::tools::{Report, Scene, clip};

pub const NAME: &str = "read_file";

const BIGGEST_FILE: u64 = 20 * 1024 * 1024;
const LONGEST_LINE: usize = 1000;
const MOST_LINES: usize = 1500;
const A_PDF: &str = "The words of a PDF can't be read here. show_page shows it to the user.";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReadFile {
    pub path: String,
    pub from_line: Option<usize>,
    pub lines: Option<usize>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Read a text or Word file, with numbered lines, or see a picture. Long files come in parts.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "from_line": { "type": "integer", "minimum": 1 },
                "lines": { "type": "integer", "minimum": 1, "description": "How many to read" },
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
        if is_picture(scene.path) {
            return scene.album.keep_file(scene.path).map(Report::picture);
        }
        if !about.is_file() || about.len() > BIGGEST_FILE {
            return Err("This file is too big to read. Use search.".into());
        }
        let mut bytes = Vec::new();
        File::open(scene.path)
            .and_then(|file| file.take(BIGGEST_FILE).read_to_end(&mut bytes))
            .map_err(|err| format!("This file can't be read: {err}."))?;
        let text = match FileKind::of(&scene.path.to_string_lossy()) {
            FileKind::Pdf => return Err(A_PDF.into()),
            FileKind::Word => documents::as_text(&documents::read_word(scene.path)?),
            _ if bytes.contains(&0) => return Err("This is not a text file.".into()),
            _ => String::from_utf8_lossy(&bytes).into_owned(),
        };
        scene.seen.saw(scene.path, Fingerprint::of(&bytes));
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let all = text.lines().count();
        if all == 0 {
            return Ok(Report {
                content: "[The file is empty]".into(),
                failed: false,
                note: Some("Empty".into()),
                output: ToolOutput::None,
                pictures: Vec::new(),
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
            let line = numbered(i + 1, &clip(line, LONGEST_LINE)) + "\n";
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
            pictures: Vec::new(),
        })
    }
}
