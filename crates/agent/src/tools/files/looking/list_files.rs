use common::ToolOutput;
use serde::Deserialize;
use serde_json::json;

use crate::project::workspace::Boundary;
use crate::provider::ToolSpec;
use crate::tools::action::report::count;
use crate::tools::files::looking::found::{Pattern, walk};
use crate::tools::{Report, Scene};

pub const NAME: &str = "list_files";

const MOST_NAMES: usize = 400;
const MOST_AT_A_GLANCE: usize = 40;
const LONGEST_GLANCE: usize = 600;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ListFiles {
    pub pattern: Option<String>,
    pub path: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "List files. Without a pattern: what is directly in a folder. With a pattern such as *.md or src/**/*.{js,ts}: every matching file below it. Ignored files are left out.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "pattern": { "type": "string" },
                "path": { "type": "string", "description": "Folder; the project folder if missing" },
            },
        }),
    }
}

impl ListFiles {
    fn pattern(&self) -> Option<&str> {
        let pattern = self.pattern.as_deref().map(str::trim);
        pattern.filter(|p| !p.is_empty() && *p != "*")
    }

    pub fn target(&self, shown: &str) -> String {
        match (self.pattern(), shown) {
            (None, ".") => "the project folder".to_owned(),
            (None, shown) => shown.to_owned(),
            (Some(pattern), ".") => pattern.to_owned(),
            (Some(pattern), shown) => format!("{pattern} in {shown}"),
        }
    }

    pub fn run(&self, scene: &Scene<'_>) -> Result<Report, String> {
        if !scene.path.exists() {
            return Err("This folder doesn't exist.".into());
        }
        if !scene.path.is_dir() {
            return Err("This is a file, not a folder. Use read_file.".into());
        }
        let pattern = self.pattern().map(Pattern::new).transpose()?;
        let depth = pattern.is_none().then_some(1);
        let mut names = Vec::new();
        let (mut size, mut more) = (0, 0);
        for entry in walk(scene.path, depth).flatten() {
            if scene.wanted.is_over() {
                return Err("Stopped.".into());
            }
            let Ok(inside) = entry.path().strip_prefix(scene.path) else {
                continue;
            };
            let folder = entry.file_type().is_some_and(|kind| kind.is_dir());
            let fits = match &pattern {
                Some(pattern) => !folder && pattern.fits(inside),
                None => !inside.as_os_str().is_empty(),
            };
            if !fits {
                continue;
            }
            let mut name = scene.boundary.show(entry.path());
            if folder {
                name.push('/');
            }
            size += name.len() + 1;
            if names.len() < MOST_NAMES && size <= scene.most_bytes {
                names.push(name);
            } else {
                more += 1;
            }
        }
        let note = count(names.len() + more, "result", "results");
        if names.is_empty() {
            return Ok(Report {
                content: "Nothing was found.".into(),
                failed: false,
                note: Some("Nothing found".into()),
                pictures: Vec::new(),
                output: ToolOutput::None,
            });
        }
        let mut content = names.join("\n");
        if more > 0 {
            content += &format!("\n[{more} more; use a narrower pattern or a folder]");
            names.push(format!("… {more} more"));
        }
        Ok(Report {
            content,
            failed: false,
            note: Some(note),
            pictures: Vec::new(),
            output: ToolOutput::Text(names),
        })
    }
}

pub fn at_a_glance(boundary: &Boundary) -> String {
    let inside = walk(boundary.root(), Some(1)).flatten();
    let names = inside.filter(|entry| entry.depth() > 0).map(|entry| {
        let folder = entry.file_type().is_some_and(|kind| kind.is_dir());
        let end = if folder { "/" } else { "" };
        format!("{}{end}", boundary.show(entry.path()))
    });
    let mut names: Vec<String> = names.collect();
    names.sort_by_key(|name| !name.ends_with('/'));
    let all = names.len();
    let mut size = 0;
    let fits = names.iter().take(MOST_AT_A_GLANCE).take_while(|name| {
        size += name.len() + 2;
        size <= LONGEST_GLANCE
    });
    let shown = fits.count();
    names.truncate(shown);
    match all - shown {
        _ if all == 0 => "nothing yet".into(),
        0 => names.join(", "),
        more => format!("{} and {more} more", names.join(", ")),
    }
}
