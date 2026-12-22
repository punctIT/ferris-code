use common::{
    Activity, ProcessStatus, Role, SessionKind, TaskState, ToolKind, ToolOutput, ToolStatus,
};

use crate::mock::sample_data::files::{MAKEFILE, SERVICE_TOML};
use crate::mock::sample_data::session_spec::{Ids, Spec, text, ws};
use crate::mock::script::{Builder, added, tasks, tool};
use crate::mock::world::MockSession;

pub(super) fn scaffold(ids: &mut Ids) -> MockSession {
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
