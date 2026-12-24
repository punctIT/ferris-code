pub(in crate::views) mod letters;

use eframe::egui::{Color32, Painter, Pos2, Ui};

use common::{Abilities, Subagent, SubagentKind, SubagentState};

use crate::state::{Action, PreviewKind};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::side_panels::details::duration;
use crate::views::side_panels::details::parts::entry::{Clicked, Entry};

pub(in crate::views) const FEW: usize = 5;

pub(in crate::views) struct Words {
    pub(in crate::views) long: &'static str,
    pub(in crate::views) short: &'static str,
    pub(in crate::views) tint: Color32,
}

pub(in crate::views) fn words(now: SubagentState) -> Words {
    let (long, short, tint) = match now {
        SubagentState::Queued => ("Waiting for its turn", "queued", color::muted()),
        SubagentState::Working => ("Working", "working", color::secondary()),
        SubagentState::NeedsInput => ("Waiting for you", "asks you", color::yellow()),
        SubagentState::Done => ("Done", "done", color::green()),
        SubagentState::Failed => ("Failed", "failed", color::red()),
        SubagentState::Stopped => ("Stopped", "stopped", color::muted()),
    };
    Words { long, short, tint }
}

pub(super) fn mark(p: &Painter, cx: &ViewContext<'_>, now: SubagentState, at: Pos2) {
    match now {
        SubagentState::Queued => widgets::waiting_badge(p, at, 5.5),
        SubagentState::Working => {
            widgets::pulse(p, at, cx.time, cx.state.reduce_motion);
        }
        SubagentState::NeedsInput => widgets::question_badge(p, at, 7.0),
        SubagentState::Done => widgets::check_badge(p, at, 7.0),
        SubagentState::Failed => widgets::failed_badge(p, at, 7.0),
        SubagentState::Stopped => widgets::stopped_badge(p, at),
    }
}

pub(in crate::views) fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &Subagent) {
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

pub(in crate::views) fn abilities(can: Abilities) -> &'static str {
    match (can.change_files, can.run_commands, can.use_servers) {
        (true, true, _) => "changes files, runs commands",
        (true, false, _) => "changes files",
        (false, true, _) => "runs commands",
        (false, false, true) => "uses MCP servers",
        (false, false, false) if can.look => "only looks",
        (false, false, false) => "its tools aren't available here",
    }
}

pub(in crate::views) fn who(kind: &SubagentKind, model: Option<&str>) -> String {
    let mut who = kind.label().to_owned();
    if let Some(model) = model {
        who += &format!(" · {model}");
    }
    who
}

pub(in crate::views) fn about(agent: &Subagent) -> String {
    let mut about = who(&agent.kind, agent.model.as_deref());
    if let Some(doing) = &agent.doing {
        about += &format!(" · {doing}");
    } else if agent.steps > 0 {
        let steps = if agent.steps == 1 { "step" } else { "steps" };
        about += &format!(" · {} {steps}", agent.steps);
    }
    if agent.state.is_over() && agent.seconds > 0 {
        about += &format!(" · {}", duration(agent.seconds.into()));
    }
    about
}

#[cfg(test)]
mod tests {
    use common::SessionId;

    use super::*;

    #[test]
    fn it_says_what_an_agent_does_then_what_it_took() {
        let mut agent = Subagent {
            session: SessionId(2),
            kind: SubagentKind::Explore,
            title: "Find it".into(),
            model: None,
            state: SubagentState::Queued,
            doing: None,
            steps: 0,
            seconds: 0,
        };
        assert_eq!(about(&agent), "Explore");
        agent.state = SubagentState::Working;
        agent.doing = Some("Read src/main.rs".into());
        agent.steps = 1;
        assert_eq!(about(&agent), "Explore · Read src/main.rs");
        agent.doing = None;
        assert_eq!(about(&agent), "Explore · 1 step");
        agent.model = Some("gemini-4-neon".into());
        (agent.state, agent.steps, agent.seconds) = (SubagentState::Done, 7, 64);
        assert_eq!(about(&agent), "Explore · gemini-4-neon · 7 steps · 1m 04s");
    }
}
