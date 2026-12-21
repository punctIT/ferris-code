//! Un fișier din workspace, citit pentru previzualizare.

use serde::{Deserialize, Serialize};

use crate::DiffLine;

/// Conținutul unui fișier, cu modificările din sesiune marcate
/// (liniile `Added` / `Removed`; restul sunt `Context`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileView {
    pub path: String,
    /// Limbajul, pentru colorare (`rust`, `toml` ...).
    pub lang: String,
    pub lines: Vec<DiffLine>,
}

impl FileView {
    /// Limbajul după extensie.
    pub fn lang_of(path: &str) -> &'static str {
        match path.rsplit('.').next().unwrap_or_default() {
            "rs" => "rust",
            "toml" => "toml",
            "md" => "markdown",
            "json" => "json",
            "sh" => "bash",
            _ => "text",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FileView;

    #[test]
    fn detects_language() {
        assert_eq!(FileView::lang_of("crates/common/src/lib.rs"), "rust");
        assert_eq!(FileView::lang_of("Makefile.toml"), "toml");
        assert_eq!(FileView::lang_of(".gitignore"), "text");
    }
}
