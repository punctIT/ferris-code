use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use common::ToolOutput;
use regex::{Regex, RegexBuilder};
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;
use crate::tools::found::{Pattern, walk};
use crate::tools::{Report, Scene, clip, count};
use crate::workspace::may_hold_secrets;

pub const NAME: &str = "search";

const MOST_MATCHES: usize = 150;
const BIGGEST_FILE: u64 = 2 * 1024 * 1024;
const LONGEST_LINE: usize = 200;
const LONG_ENOUGH: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Search {
    pub pattern: String,
    pub files: Option<String>,
    pub path: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Search in the contents of files with a regular expression. Lowercase patterns match any case. Gives path:line: text.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "pattern": { "type": "string" },
                "files": { "type": "string", "description": "Only files like this, such as *.{html,css}" },
                "path": { "type": "string", "description": "File or folder to search in" },
            },
            "required": ["pattern"],
        }),
    }
}

impl Search {
    pub fn target(&self, shown: &str) -> String {
        let pattern = clip(self.pattern.trim(), 80);
        let files = self.files.as_deref().map(str::trim);
        match (files.filter(|files| !files.is_empty()), shown) {
            (None, ".") => pattern,
            (Some(files), ".") => format!("{pattern} in {files}"),
            (None, shown) => format!("{pattern} in {shown}"),
            (Some(files), shown) => format!("{pattern} in {shown}/{files}"),
        }
    }

    fn expression(&self) -> Result<Regex, String> {
        if self.pattern.trim().is_empty() {
            return Err("The pattern is empty.".into());
        }
        let any_case = !self.pattern.chars().any(char::is_uppercase);
        let build = |pattern: &str| {
            let mut builder = RegexBuilder::new(pattern);
            builder.case_insensitive(any_case).build()
        };
        build(&self.pattern)
            .or_else(|_| build(&regex::escape(&self.pattern)))
            .map_err(|_| "This pattern is too complicated.".into())
    }

    pub fn run(&self, scene: &Scene<'_>) -> Result<Report, String> {
        if !scene.path.exists() {
            return Err("This path doesn't exist.".into());
        }
        let expression = self.expression()?;
        let files = self
            .files
            .as_deref()
            .filter(|files| !files.trim().is_empty());
        let files = files.map(Pattern::new).transpose()?;
        let started = Instant::now();
        let mut lines: Vec<String> = Vec::new();
        let (mut size, mut hidden, mut in_files) = (0, 0, 0);
        let mut unfinished = false;
        'files: for entry in walk(scene.path, None).flatten() {
            if scene.wanted.is_over() {
                return Err("Stopped.".into());
            }
            if started.elapsed() > LONG_ENOUGH {
                unfinished = true;
                break;
            }
            let path = entry.path();
            let whole = path == scene.path;
            let inside = path.strip_prefix(scene.path).unwrap_or(path);
            let file = entry.file_type().is_some_and(|kind| kind.is_file());
            if !file || (!whole && files.as_ref().is_some_and(|files| !files.fits(inside))) {
                continue;
            }
            if !whole && may_hold_secrets(path) {
                hidden += 1;
                continue;
            }
            let Some(text) = text_of(path) else {
                continue;
            };
            let shown = scene.boundary.show(path);
            let before = lines.len();
            for (number, line) in text.lines().enumerate() {
                if !expression.is_match(line) {
                    continue;
                }
                let line = clip(line.trim(), LONGEST_LINE);
                let line = format!("{shown}:{}: {line}", number + 1);
                size += line.len() + 1;
                if lines.len() == MOST_MATCHES || size > scene.most_bytes {
                    unfinished = true;
                    in_files += usize::from(lines.len() > before);
                    break 'files;
                }
                lines.push(line);
            }
            in_files += usize::from(lines.len() > before);
        }
        let mut content = lines.join("\n");
        let mut add = |text: String| {
            if !content.is_empty() {
                content.push('\n');
            }
            content += &text;
        };
        if lines.is_empty() {
            add("Nothing was found.".into());
        }
        if unfinished {
            add("[There may be more; search for something narrower]".into());
        }
        if hidden > 0 {
            let files = count(
                hidden,
                "file that may hold secrets was",
                "files that may hold secrets were",
            );
            add(format!("[{files} left out]"));
        }
        let note = if lines.is_empty() {
            "Nothing found".into()
        } else {
            let more = if unfinished { "+" } else { "" };
            let matches =
                count(lines.len(), "match", "matches").replacen(' ', &format!("{more} "), 1);
            format!("{matches} in {}", count(in_files, "file", "files"))
        };
        Ok(Report {
            content,
            failed: false,
            note: Some(note),
            output: if lines.is_empty() {
                ToolOutput::None
            } else {
                ToolOutput::Text(lines)
            },
        })
    }
}

fn text_of(path: &Path) -> Option<String> {
    if fs::metadata(path).ok()?.len() > BIGGEST_FILE {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(BIGGEST_FILE)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.contains(&0) {
        return None;
    }
    Some(match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(err) => String::from_utf8_lossy(err.as_bytes()).into_owned(),
    })
}
