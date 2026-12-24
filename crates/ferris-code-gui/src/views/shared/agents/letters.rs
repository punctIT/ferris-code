use eframe::egui::{
    Align, CursorIcon, Frame, Layout, Margin, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2,
};

use common::{Correspondent, Letter, SessionId};

use crate::state::{Action, PreviewKind};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation;

const NAMES: f32 = 20.0;
const ARROW: f32 = 10.0;

pub(in crate::views) fn letter(ui: &mut Ui, cx: &mut ViewContext<'_>, letter: &Letter) {
    let shown = Frame::new()
        .inner_margin(Margin {
            left: 12,
            ..Margin::ZERO
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.0;
            names(ui, cx, letter);
            conversation::answer_text(ui, cx, &letter.text);
        });
    let area = shown.response.rect;
    let line = Stroke::new(2.0, color::border());
    ui.painter()
        .vline(area.left() + 1.0, area.y_range().shrink(2.0), line);
}

fn names(ui: &mut Ui, cx: &mut ViewContext<'_>, letter: &Letter) {
    let size = vec2(ui.available_width(), NAMES);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let each = (ui.available_width() - ARROW) / 2.0 - 7.0;
        name(ui, cx, &letter.from, each);
        let (arrow, _) = ui.allocate_exact_size(vec2(ARROW, NAMES), Sense::hover());
        let arrow = Rect::from_center_size(arrow.center(), vec2(ARROW, ARROW));
        icons::paint(ui.painter(), arrow, Icon::ChevronRight, color::muted());
        name(ui, cx, &letter.to, each);
    });
}

fn name(ui: &mut Ui, cx: &mut ViewContext<'_>, who: &Correspondent, most: f32) {
    let opens = session_of(cx, who);
    let tint = match opens {
        Some(_) => color::text(),
        None => color::secondary(),
    };
    let text = widgets::truncated(ui.painter(), &shown(who), theme::medium(13.0), tint, most);
    let sense = opens.map_or(Sense::hover(), |_| Sense::click());
    let (rect, resp) = ui.allocate_exact_size(vec2(text.size().x, NAMES), sense);
    let at = pos2(rect.left(), rect.center().y - text.size().y / 2.0);
    ui.painter().galley(at, text, tint);
    let Some(session) = opens else {
        return;
    };
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, format!("Show {}", who.name())));
    if resp.hovered() {
        let line = Stroke::new(1.0, color::muted());
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 1.0, line);
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        cx.act(Action::OpenPreview(PreviewKind::Agent(session)));
    }
}

fn session_of(cx: &ViewContext<'_>, who: &Correspondent) -> Option<SessionId> {
    let Correspondent::Agent(name) = who else {
        return None;
    };
    let mut agents = cx.store.open.as_ref()?.agents().into_iter();
    agents.find(|a| a.title == *name).map(|a| a.session)
}

pub(in crate::views) fn shown(who: &Correspondent) -> String {
    let name = who.name();
    let first = name.chars().next().map(char::to_uppercase);
    let rest = name.chars().skip(1);
    first.into_iter().flatten().chain(rest).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_a_name_to_show() {
        let agent = Correspondent::Agent("écrire le test".into());
        let names = [Correspondent::User, Correspondent::Main, agent].map(|who| shown(&who));
        assert_eq!(names, ["You", "Main agent", "Écrire le test"]);
    }
}
