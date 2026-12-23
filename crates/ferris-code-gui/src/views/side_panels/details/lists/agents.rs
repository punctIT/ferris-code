use eframe::egui::{ScrollArea, Ui};

use common::{Subagent, SubagentState};

use crate::state::store::OpenSession;
use crate::state::{Action, DetailsList, PreviewKind};
use crate::views::ViewContext;
use crate::views::shared::agents::{FEW, row};
use crate::views::side_panels::details::parts::entry::HEIGHT;
use crate::views::side_panels::details::parts::more::link;
use crate::views::side_panels::details::parts::section::section;

pub(in crate::views::side_panels::details) fn agents(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let agents = open.agents();
    let note = summary(&agents);
    section(ui, cx, DetailsList::Agents, &note, |ui, cx| {
        if agents.is_empty() {
            return;
        }
        ScrollArea::vertical()
            .id_salt(("agents", open.summary.id.0))
            .max_height(FEW as f32 * HEIGHT)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for agent in &agents {
                    row(ui, cx, agent);
                }
            });
        if agents.len() > FEW && link(ui, &format!("Show all {}", agents.len())).clicked() {
            cx.act(Action::OpenPreview(PreviewKind::Agents));
        }
    });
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
