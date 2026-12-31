use common::{McpStatus, Origin};

use crate::desk::{Action, Desk};
use crate::dialogs::pages::none;
use crate::look::{bold, colors, ink};
use crate::panels::details::state_of_a_server;
use crate::text::markdown::rows_of;
use crate::text::width::clean;
use crate::text::{Row, Run};

pub fn agents(desk: &Desk, width: usize) -> Vec<Row> {
    let agents = &desk.prompts().agents;
    let mut rows = Vec::new();
    for agent in agents {
        let name = format!("@{}", agent.kind.name());
        let model = agent.model.as_deref().unwrap_or("the model of the chat");
        let more = format!("{} · {model}", whose(agent.origin));
        entry(&mut rows, &name, &more, &agent.description, width);
    }
    rows
}

pub fn skills(desk: &Desk, width: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    for skill in &desk.prompts().skills {
        let name = match &skill.hint {
            Some(hint) => format!("/{} {hint}", skill.name),
            None => format!("/{}", skill.name),
        };
        entry(
            &mut rows,
            &name,
            whose(skill.origin),
            &skill.description,
            width,
        );
    }
    if rows.is_empty() {
        rows.push(none("None"));
    }
    rows
}

pub fn servers(desk: &Desk, width: usize) -> Vec<Row> {
    let p = colors();
    let mut rows = Vec::new();
    for server in desk.store.servers(desk.folder()) {
        if !rows.is_empty() {
            rows.push(Row::default());
        }
        let (sign, state, tint) = state_of_a_server(&server.status);
        let tools = match server.tools.len() {
            0 => String::new(),
            1 => " · 1 tool".to_owned(),
            count => format!(" · {count} tools"),
        };
        let is_on = server.status != McpStatus::Off;
        let button = |words: &str, act| Run::new(words, ink(p.accent_text)).doing(act);
        let turn = if is_on { "[ Turn off ]" } else { "[ Turn on ]" };
        let name = server.name.clone();
        let mut end = Vec::new();
        match server.status {
            McpStatus::NeedsYes | McpStatus::Failed { .. } => {
                let start = Action::StartServer(name.clone());
                end.extend([button("[ Start ]", start), Run::new(" ", ink(p.muted))]);
            }
            McpStatus::NeedsSignIn => {
                let sign_in = Action::SignInServer(name.clone());
                end.extend([button("[ Sign in ]", sign_in), Run::new(" ", ink(p.muted))]);
            }
            _ => {}
        }
        end.push(button(turn, Action::SwitchServer(name, !is_on)));
        let mut head = Row::new(vec![
            Run::new(format!("{sign} "), ink(tint)),
            Run::new(clean(&server.name), bold(p.strong)),
            Run::new(format!("  {state}{tools}"), ink(p.secondary)),
        ]);
        head.put_at_end(end, width);
        rows.push(head);
        let place = Run::new(clean(server.place.text()), ink(p.muted));
        indented(&mut rows, place, width);
        if let McpStatus::Failed { why, .. } = &server.status {
            indented(&mut rows, Run::new(clean(why), ink(p.red)), width);
        }
    }
    if rows.is_empty() {
        rows.push(none("None"));
    }
    rows
}

fn entry(rows: &mut Vec<Row>, name: &str, more: &str, about: &str, width: usize) {
    let p = colors();
    if !rows.is_empty() {
        rows.push(Row::default());
    }
    rows.push(Row::new(vec![
        Run::new(clean(name), bold(p.strong)),
        Run::new(format!("  {more}"), ink(p.muted)),
    ]));
    indented(rows, Run::new(clean(about), ink(p.secondary)), width);
}

fn indented(rows: &mut Vec<Row>, text: Run, width: usize) {
    let space = Run::new("  ", text.look);
    let mut lines = rows_of(&[text], width.saturating_sub(2));
    for line in &mut lines {
        line.put_before(std::slice::from_ref(&space));
    }
    rows.extend(lines);
}

fn whose(origin: Origin) -> &'static str {
    match origin {
        Origin::BuiltIn => "comes with the app",
        Origin::Project => "from this project",
        Origin::Personal => "yours",
    }
}
