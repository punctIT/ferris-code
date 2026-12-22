use common::{DiffLine, DiffLineKind, FileView};

pub(super) const SERVICE_TOML: &str = r#"[package]
name = "service"
description = "The rust-code backend: talks to the model APIs."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true

[dependencies]
common.workspace = true

[lints]
workspace = true"#;

pub(super) const MAKEFILE: &str = r#"[config]
default_to_workspace = false
skip_core_tasks = true

[tasks.build]
command = "cargo"
args = ["build", "--workspace"]

[tasks.clippy]
command = "cargo"
args = ["clippy", "--workspace", "--", "-D", "warnings"]

[tasks.test]
command = "cargo"
args = ["test", "--workspace"]

[tasks.ci]
dependencies = ["fmt-check", "clippy", "build", "test"]"#;

const WORKSPACE_TOML: &str = r#"[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.95"
license = "MIT"

[workspace.dependencies]
common = { path = "crates/common" }
serde = { version = "1", features = ["derive"] }

[workspace.lints.rust]
unsafe_code = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }

[profile.release]
lto = "thin"
codegen-units = 1
strip = true"#;

const COMMON_LIB: &str = " //! Tipurile comune dintre frontend-uri și service.

 pub mod ids;
 pub mod message;
+pub mod model;
+pub mod protocol;
 pub mod session;

-pub use ids::*;
+pub use ids::{MessageId, SessionId};
 pub use message::{Block, Message, Role};";

const GITIGNORE: &str = "/target
**/*.rs.bk
.DS_Store";

pub fn file(path: &str, changed: bool) -> FileView {
    let (text, marked) = match path {
        "Cargo.toml" => (WORKSPACE_TOML, false),
        "Makefile.toml" => (MAKEFILE, false),
        "crates/service/Cargo.toml" => (SERVICE_TOML, false),
        "crates/common/src/lib.rs" => (COMMON_LIB, true),
        ".gitignore" => (GITIGNORE, false),
        _ => ("", false),
    };
    let mut lines = Vec::new();
    let mut number = 0;
    let mut push = |kind, text: &str| {
        if kind != DiffLineKind::Removed {
            number += 1;
        }
        lines.push(DiffLine {
            kind,
            number: number.max(1),
            text: text.to_owned(),
        });
    };
    if text.is_empty() {
        push(DiffLineKind::Context, &format!("// {path}"));
        push(
            DiffLineKind::Context,
            "// (the mock backend has no content for this file)",
        );
    } else if marked {
        for line in text.lines() {
            let (kind, rest) = match line.split_at_checked(1) {
                Some(("+", rest)) => (DiffLineKind::Added, rest),
                Some(("-", rest)) => (DiffLineKind::Removed, rest),
                Some((_, rest)) => (DiffLineKind::Context, rest),
                None => (DiffLineKind::Context, ""),
            };
            push(kind, rest);
        }
    } else {
        let kind = if changed {
            DiffLineKind::Added
        } else {
            DiffLineKind::Context
        };
        for line in text.lines() {
            push(kind, line);
        }
    }
    FileView {
        path: path.to_owned(),
        lang: FileView::lang_of(path),
        lines,
    }
}
