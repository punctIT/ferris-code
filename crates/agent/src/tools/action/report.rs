use common::{Picture, ToolOutput};

const LEAST: usize = 3_000;
const MOST: usize = 48_000;

pub fn most_bytes(most_tokens: u32) -> usize {
    (most_tokens as usize / 2).clamp(LEAST, MOST)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub content: String,
    pub failed: bool,
    pub note: Option<String>,
    pub output: ToolOutput,
    pub pictures: Vec<Picture>,
}

impl Report {
    pub(crate) fn picture(picture: Picture) -> Self {
        Self {
            content: String::new(),
            failed: false,
            note: Some(format!("{} × {}", picture.width, picture.height)),
            output: ToolOutput::Picture(picture.clone()),
            pictures: vec![picture],
        }
    }

    pub(crate) fn failed(why: impl Into<String>) -> Self {
        let why = why.into();
        Self {
            output: ToolOutput::Text(vec![why.clone()]),
            content: why,
            failed: true,
            note: None,
            pictures: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub why: String,
    pub shown: Option<String>,
}

impl<T: Into<String>> From<T> for Refusal {
    fn from(why: T) -> Self {
        Self {
            why: why.into(),
            shown: None,
        }
    }
}

impl From<Refusal> for Report {
    fn from(refusal: Refusal) -> Self {
        let mut report = Self::failed(refusal.why);
        if let Some(shown) = refusal.shown {
            report.content = format!("{}\n{shown}", report.content);
        }
        report
    }
}

pub(in crate::tools) fn numbered(number: usize, line: &str) -> String {
    format!("{number}\t{line}")
}

pub(in crate::tools) fn count(number: usize, one: &str, many: &str) -> String {
    match number {
        1 => format!("1 {one}"),
        number => format!("{number} {many}"),
    }
}

pub(crate) fn clip(line: &str, most: usize) -> String {
    match line.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}
