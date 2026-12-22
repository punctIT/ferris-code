mod catalog;
mod files;
mod folders;
mod scaffold_session;
mod session_spec;

use common::{Activity, Block, ProcessStatus, Role, SessionKind, TaskState, ToolKind, ToolStatus};

use crate::mock::sample_data::catalog::{models, providers};
use crate::mock::sample_data::scaffold_session::scaffold;
use crate::mock::sample_data::session_spec::{Ids, Spec, text, ws};
use crate::mock::script::{added, tasks, tool};
use crate::mock::world::World;

pub use catalog::DEFAULT_MODEL;
pub use files::file;
pub use folders::repository;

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
