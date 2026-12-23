use eframe::egui::{Rect, Ui, Vec2, pos2};

use common::{SessionId, Subagent};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::IconButton;
use crate::views::ViewContext;
use crate::views::session::conversation;
use crate::views::shared::agents::{who, words};
use crate::views::side_panels::preview::{header, right_text};

pub(in crate::views::side_panels::preview) fn agent(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    id: SessionId,
) {
    if let Some(agent) = open.agent(id) {
        heading(ui, cx, agent);
    }
    let store = cx.store;
    match store.agent.as_ref().filter(|talk| talk.summary.id == id) {
        Some(talk) => conversation::thread(ui, cx, talk),
        None => conversation::loading(ui, cx),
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
