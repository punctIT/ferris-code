use common::{
    Activity, Block, DiffLine, DiffLineKind, FileChange, MessageId, PermissionMode, ProcessId,
    ProcessStatus, Role, SessionDetails, SessionId, SessionKind, TaskState, ToolKind, ToolOutput,
    ToolStatus,
};

use crate::mock::script::{Builder, Script, background, tasks, tool};
use crate::mock::world::World;

pub struct Reply {
    pub script: Script,
    pub background: Vec<(ProcessId, Script)>,
}

fn short(text: &str, max: usize) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= max {
        one_line
    } else {
        let cut: String = one_line.chars().take(max).collect();
        format!("{}…", cut.trim_end())
    }
}

pub fn reply(
    world: &mut World,
    session: SessionId,
    kind: SessionKind,
    prompt: &str,
    model: &str,
    mode: PermissionMode,
    mut details: SessionDetails,
) -> Reply {
    let mut bg = Vec::new();
    let user_id = MessageId(world.alloc());
    let reply_id = MessageId(world.alloc());
    let mut b = Builder::new(session);
    b.message(
        0,
        user_id,
        Role::User,
        vec![Block::Text(prompt.trim().to_owned())],
    );
    b.activity(0, Activity::Thinking);
    b.message(900, reply_id, Role::Assistant, Vec::new());
    let topic = short(prompt, 60);

    match (kind, mode) {
        (SessionKind::Chat, _) => {
            b.activity(0, Activity::Working);
            b.stream(
                0,
                reply_id,
                &format!(
                    "Here's a short answer about “{topic}”, with an example ({model} is a mock for now):"
                ),
            );
            b.block(
                200,
                reply_id,
                Block::Code {
                    lang: "rust".into(),
                    code: "fn main() {\n    let names = vec![\"Ferris\", \"Corro\"];\n    for name in &names {\n        println!(\"Hello, {name}!\");\n    }\n}".into(),
                },
            );
            b.stream(
                300,
                reply_id,
                "Borrowing with `&names` lets the loop read the vector without taking ownership, so `names` is still usable afterwards.",
            );
            b.activity(100, Activity::Done);
            b.activity(3500, Activity::Idle);
        }
        (SessionKind::Code, PermissionMode::Plan) => {
            b.stream(
                0,
                reply_id,
                &format!("Here's how I'd do “{topic}”. Nothing is changed yet."),
            );
            b.block(
                250,
                reply_id,
                tasks(&[
                    ("Read the workspace layout", TaskState::Pending),
                    ("Make the change", TaskState::Pending),
                    ("Run cargo make ci", TaskState::Pending),
                ]),
            );
            b.stream(250, reply_id, "Want me to go ahead?");
            b.activity(100, Activity::NeedsInput);
        }
        (SessionKind::Code, _) => {
            b.stream(
                0,
                reply_id,
                &format!(
                    "I'll look at the workspace first, then work on “{topic}” and run the checks."
                ),
            );
            b.activity(100, Activity::Working);
            let plan = |states: [TaskState; 3]| {
                tasks(&[
                    ("Read the workspace layout", states[0]),
                    ("Make the change", states[1]),
                    ("Run cargo make ci", states[2]),
                ])
            };
            use TaskState::{Active, Done, Pending};
            let t = b.block(200, reply_id, plan([Active, Pending, Pending]));

            let read = |status| tool(ToolKind::Read, "Cargo.toml", status, ToolOutput::None);
            let r = b.block(300, reply_id, read(ToolStatus::Running));
            b.update(700, reply_id, r, read(ToolStatus::Passed));
            b.update(200, reply_id, t, plan([Done, Active, Pending]));

            let path = "crates/common/src/lib.rs";
            let diff = ToolOutput::Diff(
                [
                    (DiffLineKind::Context, 8, "pub mod ids;"),
                    (DiffLineKind::Context, 9, "pub mod message;"),
                    (DiffLineKind::Added, 10, "pub mod model;"),
                    (DiffLineKind::Added, 11, "pub mod protocol;"),
                    (DiffLineKind::Context, 12, "pub mod session;"),
                    (DiffLineKind::Removed, 13, "pub use ids::*;"),
                    (
                        DiffLineKind::Added,
                        13,
                        "pub use ids::{MessageId, SessionId};",
                    ),
                ]
                .into_iter()
                .map(|(kind, number, text)| DiffLine {
                    kind,
                    number,
                    text: text.into(),
                })
                .collect(),
            );
            let e = b.block(
                300,
                reply_id,
                tool(ToolKind::Edit, path, ToolStatus::Running, ToolOutput::None),
            );
            b.update(
                900,
                reply_id,
                e,
                tool(ToolKind::Edit, path, ToolStatus::Passed, diff),
            );
            b.update(200, reply_id, t, plan([Done, Done, Active]));

            b.command(
                300,
                reply_id,
                "cargo make ci",
                &[
                    "   Checking common v0.1.0",
                    "  Compiling service v0.1.0",
                    "  Compiling rust-code-gui v0.1.0",
                    "    Finished `dev` profile in 2.41s",
                    "test result: ok. 4 passed; 0 failed",
                ],
            );
            b.update(200, reply_id, t, plan([Done, Done, Done]));

            let pid = ProcessId(world.alloc());
            bg.push((
                pid,
                background(
                    session,
                    pid,
                    "cargo build --release",
                    b.total_ms() + 300,
                    &[
                        (900, "   Compiling proc-macro2 v1.0.95"),
                        (1100, "   Compiling serde v1.0.219"),
                        (1400, "   Compiling winit v0.30.13"),
                        (2200, "   Compiling wgpu v30.0.2"),
                        (2600, "   Compiling egui v0.38.1"),
                        (2400, "   Compiling eframe v0.38.1"),
                        (1800, "   Compiling common v0.1.0"),
                        (2600, "   Compiling rust-code-gui v0.1.0"),
                        (
                            3000,
                            "    Finished `release` profile [optimized] target(s) in 18.4s",
                        ),
                    ],
                    ProcessStatus::Exited(0),
                ),
            ));
            b.stream(
                300,
                reply_id,
                "Done: the change builds and every check passes. I also started a release build in the background; it shows up under Processes on the right.",
            );
            details.changes.insert(
                0,
                FileChange {
                    path: path.into(),
                    added: 3,
                    removed: 1,
                },
            );
            details.context_used = (details.context_used + 0.04).min(1.0);
            b.details(0, details);
            b.activity(100, Activity::Done);
            b.activity(4000, Activity::Idle);
        }
    }
    Reply {
        script: b.finish(),
        background: bg,
    }
}
