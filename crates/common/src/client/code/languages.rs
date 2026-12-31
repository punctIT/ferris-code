use std::sync::LazyLock;

use syntect::parsing::{SyntaxReference, SyntaxSet};

static KNOWN: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

pub fn language_count() -> usize {
    KNOWN.syntaxes().len().saturating_sub(1)
}

pub fn language_name(lang: &str) -> Option<&'static str> {
    find(&KNOWN, lang).map(|syntax| syntax.name.as_str())
}

pub(super) fn copy() -> SyntaxSet {
    KNOWN.clone()
}

pub(super) fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let lang = lang.trim().trim_start_matches('.');
    if lang.is_empty() {
        return None;
    }
    set.find_syntax_by_token(lang)
        .or_else(|| set.find_syntax_by_token(alias(&lang.to_ascii_lowercase())))
        .filter(|syntax| is_real(syntax))
}

pub(super) fn guess<'a>(set: &'a SyntaxSet, first_line: &str) -> Option<&'a SyntaxReference> {
    set.find_syntax_by_first_line(first_line)
        .filter(|syntax| is_real(syntax))
}

fn is_real(syntax: &SyntaxReference) -> bool {
    syntax.name != "Plain Text"
}

fn alias(lang: &str) -> &str {
    match lang {
        "shell" | "zsh" | "console" | "shellscript" | "sh" => "bash",
        "c++" => "cpp",
        "c#" | "csharp" => "cs",
        "f#" | "fsharp" => "fs",
        "golang" => "go",
        "js" | "node" => "javascript",
        "ts" => "typescript",
        "py" | "python3" => "python",
        "rb" => "ruby",
        "kt" => "kotlin",
        "yml" => "yaml",
        "md" => "markdown",
        "ps1" | "pwsh" => "powershell",
        "objc" | "objective-c" => "m",
        "docker" => "Dockerfile",
        "make" => "Makefile",
        "gitignore" => "Git Ignore",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_many_languages() {
        for lang in [
            "rust",
            "rs",
            "toml",
            "py",
            "ts",
            "tsx",
            "go",
            "c",
            "cpp",
            "java",
            "kotlin",
            "swift",
            "zig",
            "bash",
            "sh",
            "sql",
            "yaml",
            "json",
            "html",
            "css",
            "Dockerfile",
            "lua",
            "haskell",
            "elixir",
        ] {
            assert!(language_name(lang).is_some(), "{lang}");
        }
        assert_eq!(language_name("text"), None);
    }
}
