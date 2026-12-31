use common::{
    Activity, Ask, AskAbout, AskId, Block, BusyFor, Concern, Diff, DiffLine, DiffLineKind,
    FileChange, Message, MessageId, Permission, Process, ProcessId, ProcessStatus, Role,
    ServerEvent, SessionDetails, SessionId, Subagent, SubagentKind, SubagentState, Task, TaskState,
    Thoughts, ToolCall, ToolKind, ToolOutput, ToolStatus,
};

use crate::samples::world::{A_FOLDER, summary};

pub const MAIN: u64 = 11;

const ANSWER: &str =
    "The basket counted the **discount twice**: once for each product and once for the whole order.

What I changed:

- `total` takes the discount off *only at the end*
- a test keeps it that way

| Order | Before | Now |
|---|---:|---:|
| 2 mugs | 14.40 | 16.20 |
| 1 lamp | 40.50 | 45.00 |

```rust
fn total(basket: &Basket) -> Money {
    let sum = basket.items.iter().map(Item::price).sum();
    basket.discount.off(sum)
}
```

You can read more about it in [the notes](https://example.com/notes).";

pub fn conversation() -> Vec<Message> {
    let diff = [
        (
            DiffLineKind::Context,
            14,
            "fn total(basket: &Basket) -> Money {",
        ),
        (
            DiffLineKind::Removed,
            15,
            "    let sum = basket.items.iter().map(Item::reduced).sum();",
        ),
        (
            DiffLineKind::Added,
            15,
            "    let sum = basket.items.iter().map(Item::price).sum();",
        ),
        (DiffLineKind::Context, 16, "    basket.discount.off(sum)"),
        (DiffLineKind::Context, 17, "}"),
    ];
    let diff = Diff {
        lines: diff.map(line).to_vec(),
        added: 1,
        removed: 1,
    };
    let tests = [
        "running 3 tests",
        "test basket::empty ... ok",
        "test basket::two_mugs ... ok",
        "test basket::with_a_discount ... ok",
        "test result: ok. 3 passed; 0 failed",
    ];
    let question = "The total of the basket is wrong when there is a discount. Can you fix it?";
    let thoughts = Thoughts {
        text: "The discount is taken off in two places. I should look at who calls total.".into(),
        seconds: Some(4),
    };
    vec![
        message(1, Role::User, vec![Block::Text(question.into())]),
        message(
            2,
            Role::Assistant,
            vec![
                Block::Thoughts(thoughts),
                Block::Text("I'll look at how the total is counted.".into()),
                call(ToolKind::Search, "fn total", ToolOutput::None),
                call(ToolKind::Read, "src/basket.rs", ToolOutput::None),
                call(ToolKind::Edit, "src/basket.rs", ToolOutput::Diff(diff)),
                call(
                    ToolKind::Command,
                    "cargo test basket",
                    ToolOutput::Terminal(tests.map(str::to_owned).to_vec()),
                ),
                Block::Tasks(tasks()),
                Block::Agent(agent()),
                Block::Text(ANSWER.into()),
            ],
        ),
    ]
}

pub fn opened(messages: Vec<Message>) -> ServerEvent {
    ServerEvent::SessionOpened {
        summary: summary(MAIN, "Fix the total of the basket", Some(A_FOLDER)),
        messages,
        earlier: Box::default(),
        details: details(),
        team: Box::default(),
        asks: Vec::new(),
        waiting: Vec::new(),
        busy: BusyFor::default(),
    }
}

pub fn with(what: AskAbout) -> [ServerEvent; 2] {
    let session = SessionId(MAIN);
    let ask = Ask {
        id: AskId(1),
        about: what,
        from: None,
    };
    let activity = Activity::NeedsInput;
    [
        ServerEvent::ActivityChanged { session, activity },
        ServerEvent::AskOpened { session, ask },
    ]
}

pub fn permission(command: &str) -> AskAbout {
    AskAbout::Permission(Permission {
        kind: ToolKind::Command,
        target: command.into(),
        concern: Concern::RunsCommand,
        preview: ToolOutput::None,
    })
}

fn details() -> SessionDetails {
    let change = |path: &str, added, removed| FileChange {
        path: path.into(),
        added,
        removed,
    };
    SessionDetails {
        context_used: 0.42,
        changes: vec![
            change("src/basket.rs", 1, 1),
            change("tests/with_a_discount.rs", 24, 0),
        ],
        processes: vec![Process {
            id: ProcessId(1),
            command: "npm run dev".into(),
            status: ProcessStatus::Running,
            elapsed_secs: 75,
            is_awaited: false,
            output: vec!["ready on port 3000".into()],
        }],
        ..SessionDetails::default()
    }
}

fn tasks() -> Vec<Task> {
    let task = |label: &str, state| Task {
        label: label.into(),
        state,
    };
    vec![
        task("Find where the total is counted", TaskState::Done),
        task("Take the discount off once", TaskState::Done),
        task("Write a test for it", TaskState::Active),
        task("Look at the invoices too", TaskState::Pending),
    ]
}

fn agent() -> Subagent {
    Subagent {
        session: SessionId(21),
        kind: SubagentKind::Explore,
        title: "Look for other places with a discount".into(),
        model: None,
        state: SubagentState::Done,
        doing: None,
        steps: 6,
        seconds: 38,
    }
}

fn message(id: u64, role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id: MessageId(id),
        role,
        blocks,
    }
}

fn call(kind: ToolKind, target: &str, output: ToolOutput) -> Block {
    Block::Tool(ToolCall {
        kind,
        target: target.into(),
        status: ToolStatus::Passed,
        note: None,
        output,
    })
}

fn line((kind, number, text): (DiffLineKind, u32, &str)) -> DiffLine {
    DiffLine {
        kind,
        number,
        text: text.into(),
    }
}
