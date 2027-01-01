use eframe::egui::{
    Align, CursorIcon, Layout, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use common::{SessionId, WaitingMessage};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::images::pictures::{self, Detail};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

const ROW: f32 = 40.0;
const GAP: f32 = 6.0;
const MOST_ROWS: f32 = 3.5;
const PICTURE: f32 = 26.0;
const MOST_PICTURES: usize = 3;

pub fn waiting(ui: &mut Ui, cx: &mut ViewContext<'_>, session: SessionId, line: &[WaitingMessage]) {
    if line.is_empty() {
        return;
    }
    ScrollArea::vertical()
        .id_salt(("waiting-messages", session.0))
        .max_height(MOST_ROWS * (ROW + GAP))
        .auto_shrink([false, true])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            for message in line {
                ui.push_id(message.id.0, |ui| row(ui, cx, session, message));
            }
        });
    ui.add_space(GAP);
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, session: SessionId, waits: &WaitingMessage) {
    let message = waits.id;
    let size = vec2(ui.available_width(), ROW);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let label = format!("Waiting: {}", waits.text);
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));
    let p = ui.painter();
    let border = Stroke::new(1.0, color::border());
    p.rect(rect, 10, color::surface(), border, StrokeKind::Inside);
    widgets::waiting_badge(p, pos2(rect.left() + 18.0, rect.center().y), 5.5);

    let builder = UiBuilder::new()
        .max_rect(rect.shrink2(vec2(6.0, 0.0)))
        .layout(Layout::right_to_left(Align::Center));
    let buttons = ui.scope_builder(builder, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let remove = IconButton::new(Icon::Close, "Remove this message").size(28.0, 13.0);
        if ui.add(remove).clicked() {
            cx.act(Action::DropWaiting { session, message });
        }
        let edit = IconButton::new(Icon::Pencil, "Edit this message").size(28.0, 14.0);
        if ui.add(edit).clicked() {
            cx.act(Action::EditWaiting { session, message });
        }
        ui.add_space(6.0);
        let font = theme::medium(13.0);
        if waits.now {
            let sending = ui.label(RichText::new("Sending…").font(font).color(color::muted()));
            sending.on_hover_text("The agent reads it as soon as this step ends");
        } else {
            let send = widgets::text_button(ui, "Send now", font, color::accent_text(), "Send now");
            let send = send.on_hover_text("The agent gets this next to what it is doing");
            if send.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                cx.act(Action::SendWaiting { session, message });
            }
        }
        ui.min_rect().left()
    });
    let mut left = rect.left() + 34.0;
    for picture in waits.pictures.iter().take(MOST_PICTURES) {
        let middle = pos2(left + PICTURE / 2.0, rect.center().y);
        let place = Rect::from_center_size(middle, vec2(PICTURE, PICTURE));
        let path = pictures::path_of(ui.ctx(), picture);
        pictures::paint(ui.painter(), place, path.as_deref(), Detail::Small, 5);
        left = place.right() + 6.0;
    }
    let text = waits.text.replace('`', "");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let font = theme::sans(14.0);
    let room = buttons.inner - 12.0 - left;
    let text = widgets::truncated(ui.painter(), &text, font, color::text(), room);
    let area = Rect::from_min_max(pos2(left, rect.top()), pos2(left + room, rect.bottom()));
    let at = pos2(left, rect.center().y - text.size().y / 2.0);
    ui.painter().galley(at, text, color::text());
    let words = ui.interact(area, resp.id.with("text"), Sense::hover());
    if !waits.text.is_empty() {
        words.on_hover_text(&waits.text);
    }
}
