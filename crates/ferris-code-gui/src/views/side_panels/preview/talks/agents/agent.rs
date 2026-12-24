use eframe::egui::{CentralPanel, Frame, Id, Margin, Panel, Rect, Ui, Vec2, pos2};

use common::{SessionId, Subagent};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::IconButton;
use crate::views::ViewContext;
use crate::views::session::{composer, conversation};
use crate::views::shared::agents::{who, words};
use crate::views::side_panels::preview::header;
use crate::views::side_panels::preview::right_text;
use crate::views::side_panels::preview::talks::input::Input;

pub(in crate::views::side_panels::preview) fn agent(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    id: SessionId,
) {
    let known = open.agent(id);
    if let Some(agent) = known {
        heading(ui, cx, agent);
    }
    let store = cx.store;
    let talk = store.agent.as_ref().filter(|talk| talk.summary.id == id);
    if let Some(agent) = known {
        Panel::bottom(Id::unique(("agent-words", id.0)))
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin::same(12)))
            .show(ui, |ui| {
                let line = talk.map_or(&[][..], |talk| &talk.waiting);
                composer::waiting(ui, cx, id, line);
                input(agent).show(ui, cx);
            });
    }
    CentralPanel::no_frame().show(ui, |ui| match talk {
        Some(talk) => conversation::thread(ui, cx, talk),
        None => conversation::loading(ui, cx),
    });
}

fn input(agent: &Subagent) -> Input {
    Input {
        to: agent.session,
        label: "Message to this agent",
        hint: match agent.state.is_over() {
            true => "Tell it what to do next…",
            false => "Tell it something while it works…",
        },
        sends: Action::SendInSide(agent.session),
        can_stop: false,
        is_shown: true,
        takes_focus: false,
    }
}

fn heading(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &Subagent) {
    let title = who(&agent.kind, agent.model.as_deref());
    let words = words(agent.state);
    let mut stop = false;
    header(ui, None, &title, |ui, rect| {
        let mut right = rect.right() - 8.0;
        let middle = rect.center().y;
        if !agent.state.is_over() {
            let area = Rect::from_center_size(pos2(right - 13.0, middle), Vec2::splat(26.0));
            let button = IconButton::new(Icon::Stop, "Stop this agent").size(26.0, 14.0);
            stop = ui.put(area, button.color(color::red())).clicked();
            right = area.left() - 8.0;
        }
        right_text(ui, right, middle, words.long, words.tint)
    });
    if stop {
        cx.act(Action::StopAgent(agent.session));
    }
}
