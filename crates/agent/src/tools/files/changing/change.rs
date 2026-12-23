use std::path::{Path, PathBuf};

use common::{Diff, FileView, ToolKind, ToolOutput};

use crate::project::files::{Fingerprint, TextFile, Write, diff};
use crate::tools::action::report::{Refusal, numbered};
use crate::tools::files::changing::edit_file::EditFile;
use crate::tools::files::changing::write_file::WriteFile;
use crate::tools::{Kit, Report};

const NOT_WORDS: [&str; 6] = ["docx", "odt", "ods", "pptx", "xlsx", "zip"];
const MOST_SHOWN: usize = 8_000;
const NEEDS_A_PROGRAM: &str =
    "A file like this can't be written as text. Make it with a program, such as a short script.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Edit(EditFile),
    Write(WriteFile),
}

#[derive(Debug, Clone)]
pub struct Prepared {
    path: PathBuf,
    name: String,
    expected: Option<Fingerprint>,
    bytes: Vec<u8>,
    pub diff: Diff,
}

impl Change {
    pub fn path(&self) -> &str {
        match self {
            Self::Edit(edit) => &edit.path,
            Self::Write(write) => &write.path,
        }
    }

    pub fn kind(&self) -> ToolKind {
        match self {
            Self::Edit(_) => ToolKind::Edit,
            Self::Write(_) => ToolKind::Write,
        }
    }

    pub fn prepare(
        &self,
        path: &Path,
        name: &str,
        kit: &Kit,
        most_shown: usize,
    ) -> Result<Prepared, Refusal> {
        if NOT_WORDS.contains(&FileView::lang_of(name).as_str()) {
            return Err(NEEDS_A_PROGRAM.into());
        }
        let file = TextFile::read(path)?;
        if let Some(file) = &file
            && let Err(why) = kit.seen.check(path, file.fingerprint)
        {
            let shown = whole(&file.text, most_shown.min(MOST_SHOWN));
            if shown.is_some() {
                kit.seen.saw(path, file.fingerprint);
            }
            return Err(Refusal { why, shown });
        }
        let before = file.as_ref().map_or("", |file| file.text.as_str());
        let after = match (self, &file) {
            (Self::Edit(edit), Some(file)) => edit.change(file)?,
            (Self::Edit(_), None) => return Err("This file doesn't exist.".into()),
            (Self::Write(write), Some(file)) => file.as_written_here(&write.content),
            (Self::Write(write), None) => write.content.clone(),
        };
        if file.is_some() && after == before {
            return Err("The file already says exactly that.".into());
        }
        Ok(Prepared {
            path: path.to_owned(),
            name: name.to_owned(),
            expected: file.as_ref().map(|file| file.fingerprint),
            diff: diff(before, &after),
            bytes: match &file {
                Some(file) => file.bytes_with(&after),
                None => after.into_bytes(),
            },
        })
    }
}

fn whole(text: &str, most_bytes: usize) -> Option<String> {
    let lines = text.lines().enumerate();
    let lines: Vec<String> = lines.map(|(i, line)| numbered(i + 1, line)).collect();
    let shown = format!("This is what it holds now:\n{}", lines.join("\n"));
    (!lines.is_empty() && shown.len() <= most_bytes).then_some(shown)
}

impl Prepared {
    pub fn apply(self, turn: u64, kit: &Kit) -> Report {
        let written = kit.journal.write(&Write {
            turn,
            path: &self.path,
            name: &self.name,
            expected: self.expected,
            bytes: &self.bytes,
        });
        match written {
            Ok(fingerprint) => {
                kit.seen.saw(&self.path, fingerprint);
                let Diff { added, removed, .. } = self.diff;
                let done = if self.expected.is_some() {
                    "Changed"
                } else {
                    "Created"
                };
                Report {
                    content: format!("{done} {}: +{added} -{removed} lines.", self.name),
                    failed: false,
                    note: None,
                    pictures: Vec::new(),
                    output: ToolOutput::Diff(self.diff),
                }
            }
            Err(why) => Report::failed(why),
        }
    }
}
