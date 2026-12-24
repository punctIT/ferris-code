mod choices;
mod permission;
mod plan;
mod question;

use eframe::egui::{
    Color32, Frame, Label, Margin, Popup, RichText, Sense, Shadow, Stroke, Ui, Vec2, pos2, vec2,
};

use common::{Ask, AskAbout, SessionId};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, session: SessionId, ask: &Ask) {
    cx.state.reply.attend(ask.id, cx.time);
    let from = ask.from.as_ref();
    let reply = card(ui, |ui| {
        if let Some(from) = from {
            who_asks(ui, &from.title);
        }
        match &ask.about {
            AskAbout::Permission(permission) => permission::ask(ui, cx, permission),
            AskAbout::Question(question) => question::ask(ui, cx, question),
            AskAbout::Plan => plan::ask(ui, cx),
        }
    });
    if let Some(reply) = reply {
        cx.act(Action::Reply {
            session,
            ask: ask.id,
            reply,
        });
    }
}

fn who_asks(ui: &mut Ui, title: &str) {
    let size = vec2(ui.available_width(), 18.0);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    let left = row.left() + 2.0;
    let text = format!("Asked by the agent: {title}");
    let font = theme::sans(12.5);
    let text = widgets::truncated(p, &text, font, color::muted(), row.right() - left);
    let top = row.center().y - text.size().y / 2.0;
    p.galley(pos2(left, top), text, color::muted());
    ui.add_space(10.0);
}

fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(14)
        .inner_margin(Margin::same(16))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: theme::shadow(90),
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            add(ui)
        })
        .inner
}

fn heading(ui: &mut Ui, icon: Icon, tint: Color32, text: &str) {
    ui.horizontal_top(|ui| {
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        icons::paint(ui.painter(), mark.shrink(1.0), icon, tint);
        ui.add_space(10.0);
        let text = RichText::new(text)
            .font(theme::medium(15.0))
            .color(color::text());
        selection::label(ui, Label::new(text).wrap());
    });
}

fn listens(ui: &Ui, cx: &ViewContext<'_>) -> bool {
    let state = &cx.state;
    let covered = state.settings.open || state.search.open || state.dialog.is_some();
    !covered && !Popup::is_any_open(ui.ctx()) && state.reply.has_settled(cx.time)
}
