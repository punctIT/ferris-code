use eframe::egui::Ui;

use common::{Subagent, SubagentState};

use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind};
use crate::ui::theme;
use crate::views::ViewContext;
use crate::views::agents::{about, mark, words};
use crate::views::details::entry::{Clicked, Entry};
use crate::views::details::{Section, empty, section_header};

pub(super) fn agents(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let agents = open.agents();
    section_header(ui, "Agents", &summary(&agents));
    if agents.is_empty() {
        empty(ui, "Agents sent to do a part of the work show up here.");
        return;
    }
    let section = Section::new("agents", open.summary.id, agents.len());
    for agent in &agents[..section.shown(ui)] {
        row(ui, cx, agent);
    }
    section.more(ui);
}

fn summary(agents: &[&Subagent]) -> String {
    let going = agents.iter().filter(|agent| !agent.state.is_over());
    let waiting = |agent: &&&Subagent| agent.state == SubagentState::NeedsInput;
    match (agents.len(), going.clone().count()) {
        (0, _) => "none".to_owned(),
        (_, 0) => "all finished".to_owned(),
        _ if going.clone().any(|agent| waiting(&agent)) => "asks you".to_owned(),
        (_, n) => format!("{n} at work"),
    }
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &Subagent) {
    let words = words(agent.state);
    let entry = Entry {
        title: (&agent.title, theme::sans(13.5)),
        detail: Some((&about(agent), theme::sans(12.0))),
        status: (words.short, words.tint),
        can_stop: !agent.state.is_over(),
        hint: "Show what it did",
    };
    match entry.show(ui, |p, at| mark(p, cx, agent.state, at)) {
        Some(Clicked::Open) => cx.act(Action::OpenPreview(PreviewKind::Agent(agent.session))),
        Some(Clicked::Stop) => cx.act(Action::StopAgent(agent.session)),
        None => {}
    }
}
