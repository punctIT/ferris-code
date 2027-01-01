use common::client::words::elapsed;
use common::{Letter, TeamTaskState};

use crate::desk::{Action, Desk};
use crate::dialogs::pages::{heading, none};
use crate::look::{bold, colors, ink};
use crate::stage::rows::{words_of_a_letter, words_of_an_agent};
use crate::text::width::{clean, cut};
use crate::text::{Row, Run};

pub fn rows(desk: &Desk, width: usize) -> Vec<Row> {
    let p = colors();
    let Some(open) = desk.open() else {
        return Vec::new();
    };
    let agents = open.agents();
    let mut rows = vec![heading("Agents")];
    if agents.is_empty() {
        rows.push(none("  None"));
    }
    for agent in agents.into_iter().rev() {
        let (sign, state, tint) = words_of_an_agent(agent.state);
        let mut more = format!("  {state} · {}", agent.kind.label());
        if agent.seconds > 0 {
            more += &format!(" · {}", elapsed(agent.seconds.into()));
        }
        let row = Row::new(vec![
            Run::new(format!("  {sign} "), ink(tint)),
            Run::new(cut(&clean(&agent.title), width / 2), ink(p.text)),
            Run::new(more, ink(p.muted)),
        ]);
        rows.push(row.doing(Action::LookInto(agent.session)));
    }
    rows.extend([Row::default(), heading("Shared tasks")]);
    if open.team.tasks.is_empty() {
        rows.push(none("  None"));
    }
    for task in &open.team.tasks {
        let (sign, tint) = match task.state {
            TeamTaskState::Waits | TeamTaskState::Free => ("○", p.muted),
            TeamTaskState::Taken => ("●", p.accent),
            TeamTaskState::Done => ("✓", p.green),
            TeamTaskState::Failed => ("✗", p.red),
        };
        let who = task.who.as_ref().map(|who| format!("  {}", clean(who)));
        rows.push(Row::new(vec![
            Run::new(format!("  {sign} "), ink(tint)),
            Run::new(format!("{}. ", task.number), ink(p.muted)),
            Run::new(cut(&clean(task.label()), width * 2 / 3), ink(p.text)),
            Run::new(who.unwrap_or_default(), bold(p.muted)),
        ]));
    }
    rows.extend([Row::default(), heading("Messages")]);
    if open.team.letters.is_empty() {
        rows.push(none("  None"));
    }
    for letter in &open.team.letters {
        rows.extend(written(letter, width));
        rows.push(Row::default());
    }
    rows
}

fn written(letter: &Letter, width: usize) -> Vec<Row> {
    let mut rows = words_of_a_letter(letter, width.saturating_sub(2)).rows;
    for row in &mut rows {
        row.indent(&[Run::new("  ", ink(colors().muted))], false);
    }
    rows
}
