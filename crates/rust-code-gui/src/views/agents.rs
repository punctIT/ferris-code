use eframe::egui::{Color32, Painter, Pos2};

use common::{Abilities, Subagent, SubagentKind, SubagentState};

use crate::ui::theme::color;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::details::duration;

pub(super) struct Words {
    pub(super) long: &'static str,
    pub(super) short: &'static str,
    pub(super) tint: Color32,
}

pub(super) fn words(now: SubagentState) -> Words {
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
            widgets::spinner(p, at, 5.5, cx.time, cx.state.reduce_motion);
        }
        SubagentState::NeedsInput => widgets::question_badge(p, at, 7.0),
        SubagentState::Done => widgets::check_badge(p, at, 7.0),
        SubagentState::Failed => widgets::failed_badge(p, at, 7.0),
        SubagentState::Stopped => widgets::stopped_badge(p, at),
    }
}

pub(super) fn abilities(can: Abilities) -> &'static str {
    match (can.change_files, can.run_commands) {
        (true, true) => "changes files, runs commands",
        (true, false) => "changes files",
        (false, true) => "runs commands",
        (false, false) if can.look => "only looks",
        (false, false) => "its tools aren't available here",
    }
}

pub(super) fn who(kind: &SubagentKind, model: Option<&str>) -> String {
    let mut who = kind.label().to_owned();
    if let Some(model) = model {
        who += &format!(" · {model}");
    }
    who
}

pub(super) fn about(agent: &Subagent) -> String {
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
