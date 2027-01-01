use appcui::graphics::Color;
use common::client::store::OpenSession;
use common::client::words::{elapsed, short};
use common::{McpStatus, Process, ProcessStatus};

use crate::desk::{Action, Desk, Dialog};
use crate::look::{colors, ink};
use crate::panels::details::Section;
use crate::text::width::{clean, cut, width_of};
use crate::text::{Row, Run};

const MOST: usize = 5;

pub fn processes(desk: &Desk, open: &OpenSession, width: usize) -> Section {
    let all = open.details.processes.iter().rev();
    let (running, over): (Vec<_>, Vec<_>) = all.partition(|p| p.status.is_running());
    let shown = running.iter().chain(&over).take(MOST.max(running.len()));
    let rows: Vec<Row> = shown
        .map(|process| process_row(process, open.elapsed(process, desk.now()), width))
        .collect();
    match (rows.len(), running.len()) {
        (0, _) => Section::empty("Processes"),
        (_, 0) => Section::new("Processes", over.len().to_string(), rows),
        (_, running) => Section::new("Processes", format!("{running} running"), rows),
    }
}

fn process_row(process: &Process, secs: u64, width: usize) -> Row {
    let p = colors();
    let (sign, tint) = match process.status {
        ProcessStatus::Running => ("●", p.accent),
        ProcessStatus::Exited(0) => ("✓", p.green),
        ProcessStatus::Exited(_) => ("✗", p.red),
        ProcessStatus::Stopped => ("■", p.muted),
    };
    let mut end = vec![Run::new(format!("  {}", elapsed(secs)), ink(p.muted))];
    if process.status.is_running() {
        let stop = Run::new("  ×", ink(p.secondary)).doing(Action::StopProcess(process.id));
        end.push(stop);
    }
    let taken: usize = end.iter().map(|run| width_of(&run.text)).sum();
    let command = clean(&short(&process.command));
    let command = cut(&command, width.saturating_sub(taken + 2));
    let mut row = Row::new(vec![
        Run::new(format!("{sign} "), ink(tint)),
        Run::new(command, ink(p.text)),
    ]);
    row.put_at_end(end, width);
    row.doing(Action::Ask(Dialog::Process(process.id)))
}

pub fn servers(desk: &Desk, width: usize) -> Section {
    let p = colors();
    let servers = desk.store.servers(desk.folder());
    let row = |server: &common::McpServer| {
        let (sign, _, tint) = state_of_a_server(&server.status);
        let name = cut(&clean(&server.name), width.saturating_sub(2));
        let runs = vec![
            Run::new(format!("{sign} "), ink(tint)),
            Run::new(name, ink(p.text)),
        ];
        Row::new(runs).doing(Action::Ask(Dialog::Servers))
    };
    let rows: Vec<Row> = servers.iter().map(row).collect();
    match rows.len() {
        0 => Section::empty("MCP"),
        servers => Section::new("MCP", servers.to_string(), rows),
    }
}

pub fn state_of_a_server(status: &McpStatus) -> (&'static str, &'static str, Color) {
    let p = colors();
    match status {
        McpStatus::Off => ("○", "Turned off", p.muted),
        McpStatus::NeedsYes => ("?", "Waiting for your yes", p.yellow),
        McpStatus::Resting => ("○", "Starts with your next message", p.muted),
        McpStatus::Starting => ("●", "Starting…", p.secondary),
        McpStatus::Ready => ("●", "Connected", p.green),
        McpStatus::NeedsSignIn => ("?", "It needs you to sign in", p.yellow),
        McpStatus::SigningIn => ("●", "Go on in your browser", p.secondary),
        McpStatus::Failed { .. } => ("✗", "Doesn't work", p.red),
    }
}
