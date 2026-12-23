use eframe::egui::{Painter, Pos2, Ui, pos2};

use common::{Block, Subagent, SubagentState};

use crate::state::{Action, PreviewKind};
use crate::ui::icons::Icon;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::cards::reference::{Reference, between, card, state};
use crate::views::shared::agents::{about, words};

pub(in crate::views::session::conversation) fn agent_cards(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    blocks: &[Block],
) {
    let agents = blocks.iter().filter_map(|block| match block {
        Block::Agent(agent) => Some(agent),
        _ => None,
    });
    card(ui, |ui| {
        for (i, agent) in agents.enumerate() {
            if i > 0 {
                between(ui);
            }
            row(ui, cx, agent);
        }
    });
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &Subagent) {
    let row = Reference {
        icon: None,
        title: &agent.title,
        about: &about(agent),
        label: format!("Agent {}, {}", agent.title, words(agent.state).long),
    };
    if row.show(ui, |p, end| status(p, cx, agent.state, end)) {
        cx.act(Action::OpenPreview(PreviewKind::Agent(agent.session)));
    }
}

fn status(p: &Painter, cx: &ViewContext<'_>, now: SubagentState, end: Pos2) -> f32 {
    let words = words(now);
    let mark = match now {
        SubagentState::Done => Some(Icon::Check),
        SubagentState::Failed => Some(Icon::Close),
        SubagentState::Working
        | SubagentState::Queued
        | SubagentState::NeedsInput
        | SubagentState::Stopped => None,
    };
    let left = state(p, end, words.long, words.tint, mark);
    if now != SubagentState::Working {
        return left;
    }
    let spinner = pos2(left - 12.0, end.y);
    widgets::spinner(p, spinner, 5.0, cx.time, cx.state.reduce_motion);
    spinner.x - 8.0
}
