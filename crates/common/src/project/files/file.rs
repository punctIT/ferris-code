use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Piece, is_picture};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileView {
    pub path: String,
    pub place: String,
    pub version: u64,
    pub content: FileContent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileContent {
    Code { lang: String, lines: Vec<String> },
    Markdown(String),
    Page(String),
    Word(Vec<Piece>),
    Pdf,
    Picture,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoFile {
    Outside,
    Because(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignInfo {
    pub path: String,
    pub version: u64,
    pub place: Option<[i32; 2]>,
}

pub const DESIGNS: &str = "designs";

pub fn is_design(path: &str) -> bool {
    let mut folders = path.rsplit(['/', '\\']).skip(1);
    FileKind::of(path) == FileKind::Page && folders.next() == Some(DESIGNS)
}

pub fn design_of(path: &str) -> Option<String> {
    let path = path.strip_prefix("./").unwrap_or(path);
    let (folder, name) = path.split_once(['/', '\\'])?;
    let is_one = folder == DESIGNS && is_design(path);
    is_one.then(|| format!("{DESIGNS}/{name}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Text,
    Markdown,
    Page,
    Word,
    Pdf,
    Picture,
}

impl FileKind {
    pub fn of(path: &str) -> Self {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
        match ending.to_ascii_lowercase().as_str() {
            "md" | "markdown" => Self::Markdown,
            "html" | "htm" => Self::Page,
            "docx" => Self::Word,
            "pdf" => Self::Pdf,
            _ if is_picture(Path::new(path)) => Self::Picture,
            _ => Self::Text,
        }
    }
}

impl FileView {
    pub fn lang_of(path: &str) -> String {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => ext.to_ascii_lowercase(),
            _ => name.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn designs_are_pages_in_their_own_folder() {
        assert!(is_design("designs/home.html"));
        assert!(is_design(r"C:\work\app\designs\home.HTML"));
        assert!(!is_design("designs/notes.md"));
        assert!(!is_design("designs/old/home.html"));
        assert!(!is_design("home.html"));
        assert_eq!(
            design_of(r"designs\Home.html").as_deref(),
            Some("designs/Home.html")
        );
        assert_eq!(design_of("web/designs/home.html"), None);
    }

    #[test]
    fn detects_language() {
        assert_eq!(FileView::lang_of("crates/common/src/lib.rs"), "rs");
        assert_eq!(FileView::lang_of("Makefile.toml"), "toml");
        assert_eq!(FileView::lang_of("web/App.TSX"), "tsx");
        assert_eq!(FileView::lang_of("Dockerfile"), "Dockerfile");
        assert_eq!(FileView::lang_of(".gitignore"), ".gitignore");
    }

    #[test]
    fn documents_are_known_by_their_ending() {
        assert_eq!(FileKind::of("out/Report.PDF"), FileKind::Pdf);
        assert_eq!(FileKind::of("letter.docx"), FileKind::Word);
        assert_eq!(FileKind::of("README.md"), FileKind::Markdown);
        assert_eq!(FileKind::of(r"C:\pictures\a.png"), FileKind::Picture);
        assert_eq!(FileKind::of("pdf"), FileKind::Text);
    }
}
