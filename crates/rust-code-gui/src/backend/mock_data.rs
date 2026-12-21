use common::{
    Activity, Block, DiffLine, DiffLineKind, FileChange, FileView, Message, MessageId, ModelInfo,
    Process, ProcessId, ProcessStatus, ProviderInfo, ProviderKind, ProviderStatus, Role,
    SessionDetails, SessionId, SessionKind, SessionSummary, TaskState, ToolKind, ToolOutput,
    ToolStatus, Workspace,
};

use super::mock::{MockSession, World};
use super::mock_script::{Builder, added, tasks, tool};

fn models() -> Vec<ModelInfo> {
    let m =
        |id: &str, provider, name: &str, short: &str, available, note: Option<&str>| ModelInfo {
            id: id.into(),
            provider,
            name: name.into(),
            short: short.into(),
            available,
            note: note.map(Into::into),
        };
    vec![
        m(
            "claude-opus-5-5",
            ProviderKind::Anthropic,
            "Claude Opus 5.5",
            "opus-5.5",
            true,
            None,
        ),
        m(
            "claude-sonnet-5-5",
            ProviderKind::Anthropic,
            "Claude Sonnet 5.5",
            "sonnet-5.5",
            true,
            None,
        ),
        m(
            "claude-haiku-5-5",
            ProviderKind::Anthropic,
            "Claude Haiku 5.5",
            "haiku-5.5",
            true,
            None,
        ),
        m(
            "gemini-pro",
            ProviderKind::Google,
            "Gemini Pro",
            "gemini-pro",
            true,
            None,
        ),
        m(
            "gemini-flash",
            ProviderKind::Google,
            "Gemini Flash",
            "gemini-flash",
            true,
            None,
        ),
        m("gpt-5", ProviderKind::OpenAi, "GPT-5", "gpt-5", false, None),
        m(
            "gpt-5-mini",
            ProviderKind::OpenAi,
            "GPT-5 mini",
            "gpt-5-mini",
            false,
            None,
        ),
        m(
            "mistral-large",
            ProviderKind::Mistral,
            "Mistral Large",
            "mistral-large",
            false,
            None,
        ),
        m(
            "deepseek-chat",
            ProviderKind::DeepSeek,
            "DeepSeek Chat",
            "deepseek",
            false,
            None,
        ),
        m(
            "openrouter-auto",
            ProviderKind::OpenRouter,
            "Auto (OpenRouter)",
            "or-auto",
            false,
            None,
        ),
        m(
            "ollama",
            ProviderKind::Local,
            "Ollama",
            "ollama",
            false,
            Some("Not running"),
        ),
    ]
}

fn providers() -> Vec<ProviderInfo> {
    ProviderKind::ALL
        .into_iter()
        .map(|kind| {
            let mut p = ProviderInfo::new(kind);
            match kind {
                ProviderKind::Anthropic => {
                    p.key_hint = Some("sk-ant…7f3a".into());
                    p.status = ProviderStatus::Connected { models: 3 };
                }
                ProviderKind::Google => {
                    p.key_hint = Some("AIzaSy…Q9kc".into());
                    p.status = ProviderStatus::Connected { models: 2 };
                }
                ProviderKind::Local => {
                    p.status = ProviderStatus::Failed(format!("Can't reach {}", p.base_url));
                }
                _ => {}
            }
            p
        })
        .collect()
}

fn ws(folder: &str) -> Option<Workspace> {
    Some(Workspace {
        folder: format!("~/projects/{folder}"),
        branch: Some("main".into()),
    })
}

fn text(s: &str) -> Block {
    Block::Text(s.into())
}

struct Ids(u64);

impl Ids {
    fn next(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

struct Spec {
    kind: SessionKind,
    title: &'static str,
    pinned: bool,
    activity: Activity,
    workspace: Option<Workspace>,
    messages: Vec<(Role, Vec<Block>)>,
    changes: Vec<(&'static str, u32)>,
    context: f32,
    processes: Vec<(&'static str, ProcessStatus, u64, &'static [&'static str])>,
}

impl Spec {
    fn new(kind: SessionKind, title: &'static str) -> Self {
        Self {
            kind,
            title,
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
            messages: Vec::new(),
            changes: Vec::new(),
            context: 0.12,
            processes: Vec::new(),
        }
    }

    fn build(self, ids: &mut Ids) -> MockSession {
        let id = SessionId(ids.next());
        MockSession {
            summary: SessionSummary {
                id,
                kind: self.kind,
                title: self.title.into(),
                pinned: self.pinned,
                activity: self.activity,
                workspace: self.workspace,
            },
            messages: self
                .messages
                .into_iter()
                .map(|(role, blocks)| Message {
                    id: MessageId(ids.next()),
                    role,
                    blocks,
                })
                .collect(),
            details: SessionDetails {
                environment: "local".into(),
                providers_connected: 2,
                context_used: self.context,
                changes: self
                    .changes
                    .into_iter()
                    .map(|(path, added)| FileChange {
                        path: path.into(),
                        added,
                        removed: 0,
                    })
                    .collect(),
                processes: self
                    .processes
                    .into_iter()
                    .map(|(command, status, elapsed_secs, output)| Process {
                        id: ProcessId(ids.next()),
                        command: command.into(),
                        status,
                        elapsed_secs,
                        output: output.iter().map(|l| (*l).to_owned()).collect(),
                    })
                    .collect(),
            },
            on_open: None,
        }
    }
}

const SERVICE_TOML: &str = r#"[package]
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

const MAKEFILE: &str = r#"[config]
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

fn scaffold(ids: &mut Ids) -> MockSession {
    let mut spec = Spec::new(SessionKind::Code, "Scaffold rust-code workspace");
    spec.workspace = ws("rust-code");
    spec.activity = Activity::Working;
    spec.context = 0.38;
    spec.processes = vec![
        (
            "cargo watch -x check",
            ProcessStatus::Running,
            754,
            &[
                "[Running 'cargo check']",
                "    Checking common v0.1.0",
                "    Checking service v0.1.0",
                "    Checking rust-code-gui v0.1.0",
                "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.84s",
                "[Finished running. Exit status: 0]",
            ],
        ),
        (
            "cargo make run-gui",
            ProcessStatus::Running,
            128,
            &[
                "[cargo-make] INFO - cargo make 0.37.24",
                "[cargo-make] INFO - Running Task: run-gui",
                "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s",
                "     Running `target/debug/rust-code-gui`",
                "rust-code: font `ui-sans` <- C:/Windows/Fonts/segoeui.ttf",
            ],
        ),
        (
            "cargo test --workspace",
            ProcessStatus::Exited(0),
            41,
            &[
                "running 14 tests",
                "test store::tests::streams_text_into_the_last_block ... ok",
                "test state::tests::history_goes_back_and_forward ... ok",
                "test result: ok. 14 passed; 0 failed; 0 ignored",
            ],
        ),
    ];
    spec.changes = vec![
        ("crates/service/Cargo.toml", 13),
        ("Makefile.toml", 18),
        ("Cargo.toml", 24),
        (".gitignore", 3),
    ];
    spec.messages = vec![
        (
            Role::User,
            vec![text(
                "Set up a Cargo workspace called rust-code with three crates (service, rust-code-gui, rust-code-cui) and a cargo-make file that builds all of them.",
            )],
        ),
        (
            Role::Assistant,
            vec![
                text(
                    "I'll create one folder per crate under `crates/`, share the version and edition from the root `Cargo.toml`, and add a `Makefile.toml` with build, run and CI tasks.",
                ),
                tool(
                    ToolKind::Write,
                    "crates/service/Cargo.toml",
                    ToolStatus::Passed,
                    added(SERVICE_TOML),
                ),
                tool(
                    ToolKind::Write,
                    "Makefile.toml",
                    ToolStatus::Passed,
                    added(MAKEFILE),
                ),
                tool(
                    ToolKind::Bash,
                    "cargo make ci",
                    ToolStatus::Passed,
                    ToolOutput::Terminal(
                        [
                            "   Checking common v0.1.0",
                            "  Compiling service v0.1.0",
                            "    Finished `dev` profile in 0.97s",
                            "test result: ok. 0 passed; 0 failed",
                        ]
                        .map(String::from)
                        .to_vec(),
                    ),
                ),
                text(
                    "All three crates build and the checks pass. Now I'm running each binary to make sure it starts.",
                ),
                tasks(&[
                    ("Create workspace and crates", TaskState::Done),
                    ("Write Makefile.toml", TaskState::Done),
                    ("Run cargo make ci", TaskState::Done),
                    ("Run every binary", TaskState::Active),
                ]),
            ],
        ),
    ];
    let mut session = spec.build(ids);

    let sid = session.summary.id;
    let reply = session.messages[1].id;
    let count = session.messages[1].blocks.len();
    let mut b = Builder::new(sid).existing(reply, count);
    b.command(
        1200,
        reply,
        "cargo make run-all",
        &[
            "Hello, world! (service)",
            "Hello, world! (rust-code-gui)",
            "Hello, world! (rust-code-cui)",
        ],
    );
    b.update(
        200,
        reply,
        count - 1,
        tasks(&[
            ("Create workspace and crates", TaskState::Done),
            ("Write Makefile.toml", TaskState::Done),
            ("Run cargo make ci", TaskState::Done),
            ("Run every binary", TaskState::Done),
        ]),
    );
    b.stream(
        300,
        reply,
        "Every binary starts and prints its greeting. The workspace is ready.",
    );
    b.activity(100, Activity::Done);
    b.activity(4000, Activity::Idle);
    session.on_open = Some(b.finish());
    session
}

pub fn world() -> World {
    let mut ids = Ids(0);
    let mut sessions = Vec::new();

    let mut p = Spec::new(SessionKind::Code, "Provider trait design");
    p.pinned = true;
    p.workspace = ws("rust-code");
    p.processes = vec![(
        "cargo doc --no-deps",
        ProcessStatus::Exited(0),
        18,
        &[
            " Documenting common v0.1.0",
            "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.20s",
            "   Generated target/doc/common/index.html",
        ],
    )];
    p.messages = vec![
        (Role::User, vec![text("Sketch a Provider trait so the Claude and Gemini clients look the same to the service.")]),
        (
            Role::Assistant,
            vec![
                text("One trait with a streaming call is enough to start. Each provider turns its own API events into ours:"),
                Block::Code {
                    lang: "rust".into(),
                    code: "pub trait Provider: Send + Sync {\n    fn id(&self) -> &str;\n    fn models(&self) -> Vec<ModelInfo>;\n    async fn stream(&self, req: ChatRequest) -> Result<EventStream, ProviderError>;\n}".into(),
                },
                text("`EventStream` yields text deltas and tool calls, so the GUI never needs to know which API answered."),
            ],
        ),
    ];
    sessions.push(p.build(&mut ids));

    sessions.push(scaffold(&mut ids));

    let mut s = Spec::new(SessionKind::Code, "Add common crate");
    s.workspace = ws("rust-code");
    s.changes = vec![
        ("crates/common/Cargo.toml", 9),
        ("crates/common/src/lib.rs", 5),
        ("Cargo.toml", 2),
    ];
    s.messages = vec![
        (
            Role::User,
            vec![text(
                "Add a common crate for the types shared by the frontends and the service.",
            )],
        ),
        (
            Role::Assistant,
            vec![
                text(
                    "Added `crates/common` as a library and made the three binaries depend on it through the workspace.",
                ),
                tool(
                    ToolKind::Write,
                    "crates/common/Cargo.toml",
                    ToolStatus::Passed,
                    added(
                        "[package]\nname = \"common\"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\nserde.workspace = true",
                    ),
                ),
                text("It builds, and `cargo make ci` passes."),
            ],
        ),
    ];
    sessions.push(s.build(&mut ids));

    let mut s = Spec::new(SessionKind::Code, "egui layout spike");
    s.workspace = ws("rust-code");
    s.activity = Activity::NeedsInput;
    s.processes = vec![(
        "cargo run -p rust-code-gui",
        ProcessStatus::Stopped,
        312,
        &[
            "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s",
            "     Running `target/debug/rust-code-gui`",
        ],
    )];
    s.messages = vec![
        (
            Role::User,
            vec![text(
                "Try a three-column layout in egui: sidebar, conversation, details.",
            )],
        ),
        (
            Role::Assistant,
            vec![
                text(
                    "The sidebar and the conversation are in place, with the composer pinned to the bottom.",
                ),
                tasks(&[
                    ("Sidebar with session groups", TaskState::Done),
                    ("Conversation and composer", TaskState::Done),
                    ("Details panel", TaskState::Pending),
                ]),
                text("Should the details panel be resizable, or a fixed 300 px like the design?"),
            ],
        ),
    ];
    sessions.push(s.build(&mut ids));

    let mut s = Spec::new(SessionKind::Code, "Gemini streaming client");
    s.workspace = ws("playground");
    s.processes = vec![(
        "cargo test -p gemini-stream",
        ProcessStatus::Exited(101),
        9,
        &[
            "running 3 tests",
            "test parses_chunks ... ok",
            "test skips_keepalive ... ok",
            "test reconnects_after_drop ... FAILED",
            "test result: FAILED. 2 passed; 1 failed",
            "error: test failed, to rerun pass `-p gemini-stream --lib`",
        ],
    )];
    s.messages = vec![
        (Role::User, vec![text("Write a small client that streams a Gemini reply and prints it as it arrives.")]),
        (
            Role::Assistant,
            vec![
                text("The client reads the server-sent events line by line and prints each text part:"),
                Block::Code {
                    lang: "rust".into(),
                    code: "while let Some(line) = lines.next_line().await? {\n    if let Some(json) = line.strip_prefix(\"data: \") {\n        let chunk: Chunk = serde_json::from_str(json)?;\n        print!(\"{}\", chunk.text());\n    }\n}".into(),
                },
            ],
        ),
    ];
    sessions.push(s.build(&mut ids));

    let mut s = Spec::new(SessionKind::Code, "Tokio channels test");
    s.workspace = ws("playground");
    s.messages = vec![
        (
            Role::User,
            vec![text("Show me mpsc vs broadcast in tokio with a tiny test.")],
        ),
        (
            Role::Assistant,
            vec![text(
                "`mpsc` has many senders and one receiver; `broadcast` gives every receiver its own copy of each message. The test in `tests/channels.rs` checks both.",
            )],
        ),
    ];
    sessions.push(s.build(&mut ids));

    let mut c = Spec::new(SessionKind::Chat, "Rust ownership notes");
    c.pinned = true;
    c.messages = vec![
        (
            Role::User,
            vec![text("Give me the three ownership rules in one line each.")],
        ),
        (
            Role::Assistant,
            vec![text(
                "Each value has one owner. When the owner goes out of scope, the value is dropped. You can have many `&T` or one `&mut T`, never both at once.",
            )],
        ),
    ];
    sessions.push(c.build(&mut ids));

    let mut c = Spec::new(SessionKind::Chat, "Explain Rust lifetimes");
    c.messages = vec![
        (Role::User, vec![text("Why can't I return a reference to a String I created inside a function?")]),
        (
            Role::Assistant,
            vec![
                text(
                    "Because the `String` is dropped when the function returns, so a reference to it would point to freed memory. Return an owned `String` instead, or tie the result to the inputs with a lifetime:",
                ),
                Block::Code {
                    lang: "rust".into(),
                    code: "fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {\n    if a.len() > b.len() { a } else { b }\n}".into(),
                },
                text("Here `'a` says the returned reference is valid only as long as both inputs are."),
            ],
        ),
    ];
    sessions.push(c.build(&mut ids));

    let mut c = Spec::new(SessionKind::Chat, "egui or iced for a desktop app?");
    c.messages = vec![
        (
            Role::User,
            vec![text("egui or iced for a desktop coding agent?")],
        ),
        (
            Role::Assistant,
            vec![text(
                "egui is immediate mode: the UI is redrawn from your state every frame, which fits a streaming chat well. iced is retained and Elm-like, nicer for big forms. For this app, egui is the simpler fit.",
            )],
        ),
    ];
    sessions.push(c.build(&mut ids));

    let mut c = Spec::new(SessionKind::Chat, "Tokio select! example");
    c.activity = Activity::NeedsInput;
    c.messages = vec![
        (
            Role::User,
            vec![text("How do I stop a stream when the user presses Esc?")],
        ),
        (
            Role::Assistant,
            vec![text(
                "Race the stream against a cancel signal with `tokio::select!`. Do you already have a channel for UI events, or should I show one?",
            )],
        ),
    ];
    sessions.push(c.build(&mut ids));

    let mut c = Spec::new(SessionKind::Chat, "Wording for the README");
    c.messages = vec![
        (
            Role::User,
            vec![text("One sentence for the top of the README.")],
        ),
        (
            Role::Assistant,
            vec![text(
                "rust-code is a desktop and terminal coding agent written in Rust that works with Claude, Gemini and local models.",
            )],
        ),
    ];
    sessions.push(c.build(&mut ids));

    World::new(sessions, models(), providers(), ids.0)
}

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
