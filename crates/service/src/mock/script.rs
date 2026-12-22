use std::collections::HashMap;

use common::{
    Activity, Block, DiffLine, DiffLineKind, Message, MessageId, Process, ProcessId, ProcessStatus,
    Role, ServerEvent, SessionDetails, SessionId, Task, TaskState, ToolCall, ToolKind, ToolOutput,
    ToolStatus,
};

pub type Script = Vec<(u64, ServerEvent)>;

pub struct Builder {
    session: SessionId,
    steps: Script,
    blocks: HashMap<MessageId, usize>,
}

impl Builder {
    pub fn new(session: SessionId) -> Self {
        Self {
            session,
            steps: Vec::new(),
            blocks: HashMap::new(),
        }
    }

    pub fn existing(mut self, message: MessageId, count: usize) -> Self {
        self.blocks.insert(message, count);
        self
    }

    pub fn finish(self) -> Script {
        self.steps
    }

    pub fn total_ms(&self) -> u64 {
        self.steps.iter().map(|(d, _)| d).sum()
    }

    fn at(&mut self, delay_ms: u64, ev: ServerEvent) {
        self.steps.push((delay_ms, ev));
    }

    pub fn activity(&mut self, delay_ms: u64, activity: Activity) {
        let session = self.session;
        self.at(delay_ms, ServerEvent::ActivityChanged { session, activity });
    }

    pub fn message(&mut self, delay_ms: u64, id: MessageId, role: Role, blocks: Vec<Block>) {
        self.blocks.insert(id, blocks.len());
        let session = self.session;
        self.at(
            delay_ms,
            ServerEvent::MessageStarted {
                session,
                message: Message { id, role, blocks },
            },
        );
    }

    pub fn block(&mut self, delay_ms: u64, message: MessageId, block: Block) -> usize {
        let count = self.blocks.entry(message).or_default();
        let index = *count;
        *count += 1;
        let session = self.session;
        self.at(
            delay_ms,
            ServerEvent::BlockAdded {
                session,
                message,
                block,
            },
        );
        index
    }

    pub fn update(&mut self, delay_ms: u64, message: MessageId, index: usize, block: Block) {
        let session = self.session;
        self.at(
            delay_ms,
            ServerEvent::BlockUpdated {
                session,
                message,
                index,
                block,
            },
        );
    }

    pub fn stream(&mut self, delay_ms: u64, message: MessageId, text: &str) {
        self.block(delay_ms, message, Block::Text(String::new()));
        let session = self.session;
        for (i, word) in text.split_inclusive(' ').enumerate() {
            let pause = 28 + (i as u64 * 37) % 45;
            self.at(
                pause,
                ServerEvent::TextDelta {
                    session,
                    message,
                    text: word.to_owned(),
                },
            );
        }
    }

    pub fn command(&mut self, delay_ms: u64, message: MessageId, cmd: &str, lines: &[&str]) {
        let call = |status, lines: &[&str]| {
            Block::Tool(ToolCall {
                kind: ToolKind::Bash,
                target: cmd.to_owned(),
                status,
                output: ToolOutput::Terminal(lines.iter().map(|l| (*l).to_owned()).collect()),
            })
        };
        let index = self.block(delay_ms, message, call(ToolStatus::Running, &[]));
        for n in 1..=lines.len() {
            self.update(380, message, index, call(ToolStatus::Running, &lines[..n]));
        }
        self.update(300, message, index, call(ToolStatus::Passed, lines));
    }

    pub fn details(&mut self, delay_ms: u64, details: SessionDetails) {
        let session = self.session;
        self.at(delay_ms, ServerEvent::DetailsChanged { session, details });
    }
}

pub fn background(
    session: SessionId,
    id: ProcessId,
    command: &str,
    start_ms: u64,
    lines: &[(u64, &str)],
    end: ProcessStatus,
) -> Script {
    let snapshot = |status, elapsed_ms: u64, output: &[String]| ServerEvent::ProcessUpdated {
        session,
        process: Process {
            id,
            command: command.to_owned(),
            status,
            elapsed_secs: elapsed_ms / 1000,
            output: output.to_vec(),
        },
    };
    let mut output = Vec::new();
    let mut elapsed = 0;
    let mut script = vec![(start_ms, snapshot(ProcessStatus::Running, 0, &output))];
    for (delay, line) in lines {
        elapsed += delay;
        output.push((*line).to_owned());
        script.push((*delay, snapshot(ProcessStatus::Running, elapsed, &output)));
    }
    script.push((400, snapshot(end, elapsed + 400, &output)));
    script
}

pub fn tasks(items: &[(&str, TaskState)]) -> Block {
    Block::Tasks(
        items
            .iter()
            .map(|(label, state)| Task {
                label: (*label).to_owned(),
                state: *state,
            })
            .collect(),
    )
}

pub fn tool(kind: ToolKind, target: &str, status: ToolStatus, output: ToolOutput) -> Block {
    Block::Tool(ToolCall {
        kind,
        target: target.to_owned(),
        status,
        output,
    })
}

pub fn added(text: &str) -> ToolOutput {
    ToolOutput::Diff(
        text.lines()
            .enumerate()
            .map(|(i, l)| DiffLine {
                kind: DiffLineKind::Added,
                number: i as u32 + 1,
                text: l.to_owned(),
            })
            .collect(),
    )
}
