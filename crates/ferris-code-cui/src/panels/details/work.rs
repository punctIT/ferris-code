use common::client::store::OpenSession;
use common::client::words::elapsed;
use common::{Block, FileChange, SubagentState, Task, TaskState};

use crate::desk::{Action, Dialog};
use crate::look::{colors, ink};
use crate::panels::details::{Section, all, quiet};
use crate::stage::rows::{mark_of_a_task, words_of_an_agent};
use crate::text::markdown::rows_of;
use crate::text::width::{clean, cut, cut_start, width_of};
use crate::text::{Row, Run};

const MOST_AGENTS: usize = 5;
const MOST_CHANGES: usize = 5;
const MOST_TASKS: usize = 5;
const SIGN: usize = 2;

pub fn tasks(open: &OpenSession, width: usize) -> Section {
    const NAME: &str = "Tasks";
    let blocks = open.messages.iter().rev();
    let mut blocks = blocks.flat_map(|message| message.blocks.iter().rev());
    let known = blocks.find_map(|block| match block {
        Block::Tasks(tasks) => Some(tasks.as_slice()),
        _ => None,
    });
    let Some(tasks) = known else {
        return Section::empty(NAME);
    };
    let left: Vec<&Task> = tasks
        .iter()
        .filter(|task| task.state != TaskState::Done)
        .collect();
    let mut rows: Vec<Row> = left
        .iter()
        .take(MOST_TASKS)
        .flat_map(|task| task_rows(task, width))
        .collect();
    if left.len() > MOST_TASKS {
        let more = format!("  and {} more", left.len() - MOST_TASKS);
        rows.push(Row::of(more, ink(colors().muted)));
    }
    let done = tasks.len() - left.len();
    Section::new(NAME, format!("{done} of {}", tasks.len()), rows)
}

fn task_rows(task: &Task, width: usize) -> Vec<Row> {
    let (sign, look) = mark_of_a_task(task.state);
    let sign = Run::new(sign.text.trim_start(), sign.look);
    let most = width.saturating_sub(SIGN);
    let label = clean(&task.label);
    if task.state != TaskState::Active {
        return vec![Row::new(vec![sign, Run::new(cut(&label, most), look)])];
    }
    let mut rows = rows_of(&[Run::new(label, look)], most);
    for (place, row) in rows.iter_mut().enumerate() {
        let before = if place == 0 {
            sign.clone()
        } else {
            Run::new("  ", look)
        };
        row.put_before(&[before]);
    }
    rows
}

pub fn agents(open: &OpenSession, width: usize) -> Section {
    let agents = open.agents();
    let (busy, over): (Vec<_>, Vec<_>) = agents
        .into_iter()
        .rev()
        .partition(|agent| !agent.state.is_over());
    let count = busy.len() + over.len();
    let shown = busy.iter().chain(&over).take(MOST_AGENTS.max(busy.len()));
    let mut rows: Vec<Row> = shown.map(|agent| agent_row(agent, width)).collect();
    if count > rows.len() {
        let all = all(format!("All {count} agents"));
        rows.push(all.doing(Action::Ask(Dialog::Team)));
    }
    let summary = match busy.len() {
        0 => count.to_string(),
        busy => format!("{busy} working"),
    };
    match count {
        0 => Section::empty("Agents"),
        _ => Section::new("Agents", summary, rows),
    }
}

fn agent_row(agent: &common::Subagent, width: usize) -> Row {
    let p = colors();
    let (sign, _, tint) = words_of_an_agent(agent.state);
    let color = if agent.state == SubagentState::Working {
        p.text
    } else {
        p.secondary
    };
    let took = if agent.state.is_over() && agent.seconds > 0 {
        format!("  {}", elapsed(agent.seconds.into()))
    } else {
        String::new()
    };
    let room = width.saturating_sub(SIGN + width_of(&took));
    let mut row = Row::new(vec![
        Run::new(format!("{sign} "), ink(tint)),
        Run::new(cut(&clean(&agent.title), room), ink(color)),
    ]);
    row.put_at_end(quiet(took), width);
    row.doing(Action::LookInto(agent.session))
}

pub fn changes(open: &OpenSession, width: usize) -> Section {
    let changes = &open.details.changes;
    let shown = changes.iter().rev().take(MOST_CHANGES);
    let mut rows: Vec<Row> = shown.map(|change| change_row(change, width)).collect();
    if changes.len() > rows.len() {
        let all = all(format!("All {} files", changes.len()));
        rows.push(all.doing(Action::Ask(Dialog::Changes)));
    }
    match changes.len() {
        0 => Section::empty("Changes"),
        1 => Section::new("Changes", "1 file".to_owned(), rows),
        files => Section::new("Changes", format!("{files} files"), rows),
    }
}

pub fn change_row(change: &FileChange, width: usize) -> Row {
    let p = colors();
    let mut end = vec![Run::new(format!("  +{}", change.added), ink(p.green))];
    if change.removed > 0 {
        end.push(Run::new(format!(" −{}", change.removed), ink(p.red)));
    }
    let taken: usize = end.iter().map(|run| width_of(&run.text)).sum();
    let path = clean(&change.path);
    let (folder, name) = path
        .rsplit_once('/')
        .map_or(("", path.as_str()), |(folder, name)| {
            (&path[..=folder.len()], name)
        });
    let room = width.saturating_sub(taken);
    let name = cut_start(name, room);
    let folder = match room.saturating_sub(width_of(&name)) {
        0..4 => String::new(),
        left => cut_start(folder, left),
    };
    let mut row = Row::new(vec![
        Run::new(folder, ink(p.muted)),
        Run::new(name, ink(p.text)),
    ]);
    row.put_at_end(end, width);
    row.doing(Action::Ask(Dialog::Changes))
}
