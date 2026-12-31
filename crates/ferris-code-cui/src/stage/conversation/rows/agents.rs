use appcui::graphics::Color;
use common::{Correspondent, Letter, Subagent, SubagentState};

use crate::desk::Action;
use crate::look::{bold, colors, ink};
use crate::stage::conversation::rows::took;
use crate::text::markdown::{Page, read};
use crate::text::width::{cut, width_of};
use crate::text::{Row, Run};

pub fn words(state: SubagentState) -> (&'static str, &'static str, Color) {
    let p = colors();
    match state {
        SubagentState::Queued => ("○", "Waiting for its turn", p.muted),
        SubagentState::Working => ("●", "Working", p.secondary),
        SubagentState::NeedsInput => ("?", "Waiting for you", p.yellow),
        SubagentState::Done => ("✓", "Done", p.green),
        SubagentState::Failed => ("✗", "Failed", p.red),
        SubagentState::Stopped => ("■", "Stopped", p.muted),
    }
}

pub fn card(agent: &Subagent, width: usize) -> Vec<Row> {
    let p = colors();
    let (sign, state, tint) = words(agent.state);
    let end = vec![Run::new(format!("{sign} {state}"), ink(tint))];
    let left = width.saturating_sub(width_of(state) + 8);
    let mut head = Row::new(vec![
        Run::new("◆ ", ink(p.function)),
        Run::new(cut(&agent.title, left), bold(p.text)),
    ]);
    head.put_at_end(end, width);
    head.pulses = agent.state == SubagentState::Working;
    let about = cut(&about(agent), width.saturating_sub(2));
    let about = vec![Run::new("  ", ink(p.muted)), Run::new(about, ink(p.muted))];
    let act = Action::LookInto(agent.session);
    vec![head.doing(act.clone()), Row::new(about).doing(act)]
}

fn about(agent: &Subagent) -> String {
    let mut about = agent.kind.label().to_owned();
    if let Some(model) = &agent.model {
        about += &format!(" · {model}");
    }
    match (&agent.doing, agent.steps) {
        (Some(doing), _) => about += &format!(" · {doing}"),
        (None, 0) => {}
        (None, 1) => about += " · 1 step",
        (None, steps) => about += &format!(" · {steps} steps"),
    }
    if agent.state.is_over() && agent.seconds > 0 {
        about += &format!(" · {}", took(agent.seconds));
    }
    about
}

pub fn letter(letter: &Letter, width: usize) -> Page {
    let p = colors();
    let mut page = read(&letter.text, width.saturating_sub(2));
    let names = Row::new(vec![
        Run::new(shown(&letter.from), bold(p.text)),
        Run::new(" → ", ink(p.muted)),
        Run::new(shown(&letter.to), bold(p.text)),
    ]);
    page.rows.insert(0, names);
    for row in &mut page.rows {
        row.indent(&[Run::new("▏ ", ink(p.function))], false);
    }
    page
}

fn shown(who: &Correspondent) -> String {
    let name = who.name();
    let first = name.chars().next().map(char::to_uppercase);
    let rest = name.chars().skip(1);
    first.into_iter().flatten().chain(rest).collect()
}
