use std::path::Path;

use globset::{GlobBuilder, GlobMatcher};
use ignore::{Walk, WalkBuilder};

pub struct Pattern {
    matcher: GlobMatcher,
    whole_path: bool,
}

impl Pattern {
    pub fn new(pattern: &str) -> Result<Self, String> {
        let pattern = pattern.trim().trim_start_matches("./");
        let glob = GlobBuilder::new(pattern)
            .literal_separator(true)
            .case_insensitive(cfg!(target_os = "windows"))
            .build()
            .map_err(|_| format!("{pattern} is not a valid pattern for file names."))?;
        Ok(Self {
            matcher: glob.compile_matcher(),
            whole_path: pattern.contains('/'),
        })
    }

    pub fn fits(&self, inside: &Path) -> bool {
        if self.whole_path {
            self.matcher.is_match(inside)
        } else {
            inside
                .file_name()
                .is_some_and(|name| self.matcher.is_match(name))
        }
    }
}

pub fn walk(folder: &Path, depth: Option<usize>) -> Walk {
    WalkBuilder::new(folder)
        .hidden(false)
        .require_git(false)
        .follow_links(false)
        .max_depth(depth)
        .filter_entry(|entry| entry.file_name() != ".git")
        .sort_by_file_path(Ord::cmp)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_without_folders_fits_a_name_anywhere() {
        let fits = |pattern: &str, path: &str| Pattern::new(pattern).unwrap().fits(Path::new(path));
        assert!(fits("*.rs", "src/deep/main.rs"));
        assert!(fits("*.{rs,toml}", "Cargo.toml"));
        assert!(fits("src/**/*.rs", "src/deep/main.rs"));
        assert!(fits("./src/*.rs", "src/main.rs"));
        assert!(fits("**/*.rs", "main.rs"));
        assert!(!fits("src/*.rs", "src/deep/main.rs"));
        assert!(!fits("*.rs", "src/main.rs.txt"));
        assert!(Pattern::new("[a").is_err());
    }
}
