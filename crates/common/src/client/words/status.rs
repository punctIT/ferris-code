use crate::client::store::OpenSession;
use crate::client::words::busy_words::{THINKING, busy_words};
use crate::{Activity, Block, Role, ToolKind, ToolStatus};

const LONGEST_COMMAND: usize = 48;

pub fn doing(open: &OpenSession, now: f64, model_draws: bool, is_calm: bool) -> String {
    match open.summary.activity {
        Activity::Offline => return "No connection to the model. Trying again…".into(),
        Activity::NeedsInput => return "Waiting for your answer".into(),
        Activity::Queued => return "Waiting for its turn".into(),
        Activity::Asleep => return awaited(open),
        Activity::Working => {
            if let Some(agents) = agents_at_work(open) {
                return agents;
            }
        }
        _ => {}
    }
    match open.seconds_to_wait(now) {
        Some(0) => "Continuing…".into(),
        Some(secs) => format!("Limit reached, continuing in {}", elapsed(secs.into())),
        None if draws(open, model_draws) => "Drawing…".into(),
        None if is_calm => THINKING.into(),
        None => {
            let secs = open.busy_since.map_or(0.0, |since| now - since);
            let answer = open.messages.last().map_or(0, |message| message.id.0);
            busy_words(secs, answer).into()
        }
    }
}

fn awaited(open: &OpenSession) -> String {
    let processes = open.details.processes.iter();
    let running = processes.filter(|p| p.is_awaited && p.status.is_running());
    let running: Vec<&str> = running.map(|p| p.command.as_str()).collect();
    match running[..] {
        [] => "Waiting for a command".into(),
        [only] => format!("Waiting for {}", short(only)),
        _ => format!("Waiting for {} commands", running.len()),
    }
}

pub fn short(command: &str) -> String {
    let line = command.lines().next().unwrap_or_default();
    match line.char_indices().nth(LONGEST_COMMAND) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line.to_owned(),
    }
}

fn draws(open: &OpenSession, model_draws: bool) -> bool {
    let last = open.messages.last();
    let answer = last.filter(|message| message.role == Role::Assistant);
    match answer.and_then(|message| message.blocks.last()) {
        Some(Block::Tool(call)) => {
            call.kind == ToolKind::Draw && call.status == ToolStatus::Running
        }
        Some(_) => false,
        None => model_draws,
    }
}

fn agents_at_work(open: &OpenSession) -> Option<String> {
    let agents = open.agents().into_iter();
    let agents = agents.filter(|agent| !agent.state.is_over());
    match agents.count() {
        0 => None,
        1 => Some("An agent is at work".into()),
        agents => Some(format!("{agents} agents are at work")),
    }
}

pub fn elapsed(secs: u64) -> String {
    match (secs / 3600, secs / 60 % 60, secs % 60) {
        (0, 0, secs) => format!("{secs}s"),
        (0, minutes, secs) => format!("{minutes}m {secs:02}s"),
        (hours, minutes, _) => format!("{hours}h {minutes:02}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(elapsed(12), "12s");
        assert_eq!(elapsed(65), "1m 05s");
        assert_eq!(elapsed(3 * 3600 + 4 * 60 + 9), "3h 04m");
    }

    #[test]
    fn a_long_command_is_shortened() {
        assert_eq!(short("cargo build\ncargo test"), "cargo build");
        assert_eq!(short(&"ă".repeat(60)), format!("{}…", "ă".repeat(48)));
    }
}
