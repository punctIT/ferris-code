use serde::{Deserialize, Serialize};

use crate::DiffLine;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileView {
    pub path: String,
    pub lang: String,
    pub lines: Vec<DiffLine>,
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
    use super::FileView;

    #[test]
    fn detects_language() {
        assert_eq!(FileView::lang_of("crates/common/src/lib.rs"), "rs");
        assert_eq!(FileView::lang_of("Makefile.toml"), "toml");
        assert_eq!(FileView::lang_of("web/App.TSX"), "tsx");
        assert_eq!(FileView::lang_of("Dockerfile"), "Dockerfile");
        assert_eq!(FileView::lang_of(".gitignore"), ".gitignore");
    }
}
