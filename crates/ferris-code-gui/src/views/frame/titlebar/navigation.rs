use eframe::egui::{
    Align, Color32, CursorIcon, Frame, Layout, Margin, Popup, Rect, Role, Sense, Stroke, Ui, Vec2,
    WidgetInfo,
};

use common::SessionKind;

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::surfaces::glass;
use crate::ui::theme::color;
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

pub(super) const NAV_BUTTON: f32 = 34.0;
pub(super) const NAV_BUTTON_MIN: f32 = 26.0;
pub(super) const SEGMENTED_W: f32 = 2.0 * 36.0 + 2.0 + 2.0 * 2.0;

pub(super) fn navigation(ui: &mut Ui, cx: &mut ViewContext<'_>, button: f32) {
    ui.spacing_mut().item_spacing.x = 2.0;
    let menu = ui.add(IconButton::new(Icon::Menu, "Menu").size(button, 18.0));
    Popup::menu(&menu)
        .frame(glass::menu())
        .width(220.0)
        .show(|ui| {
            if widgets::menu_item(ui, "New session", Some("Ctrl N")).clicked() {
                cx.act(Action::NewSession);
            }
            if widgets::menu_item(ui, "Search", Some("Ctrl K")).clicked() {
                cx.act(Action::ToggleSearch);
            }
            if widgets::menu_item(ui, "Settings", Some("Ctrl ,")).clicked() {
                cx.act(Action::OpenSettings(None));
            }
            widgets::menu_divider(ui);
            if widgets::menu_item(ui, "Quit", Some("Ctrl Q")).clicked() {
                cx.act(Action::Quit);
            }
        });

    let sidebar_label = if cx.state.sidebar.open {
        "Hide sidebar (Ctrl B)"
    } else {
        "Show sidebar (Ctrl B)"
    };
    if ui
        .add(IconButton::new(Icon::Sidebar, sidebar_label).size(button, 18.0))
        .clicked()
    {
        cx.act(Action::ToggleSidebar);
    }
    for (forward, icon, label, enabled) in [
        (false, Icon::Back, "Back", cx.state.can_go_back()),
        (true, Icon::Forward, "Forward", cx.state.can_go_forward()),
    ] {
        let fg = if enabled {
            color::secondary()
        } else {
            color::disabled()
        };
        if ui
            .add(IconButton::new(icon, label).size(button, 18.0).color(fg))
            .clicked()
            && enabled
        {
            cx.act(Action::History { forward });
        }
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| segmented(ui, cx));
}

fn segmented(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(9)
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                let mut items = [
                    (SessionKind::Chat, Icon::Chat, "Chat"),
                    (SessionKind::Code, Icon::Code, "Code"),
                ];
                if ui.layout().prefer_right_to_left() {
                    items.reverse();
                }
                for (kind, icon, label) in items {
                    let on = cx.state.kind == kind;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
                    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, label));
                    let fill = if on {
                        color::segment_on()
                    } else if resp.hovered() {
                        color::selected()
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, 7, fill);
                    let fg = if on {
                        color::accent_text()
                    } else {
                        color::muted()
                    };
                    icons::paint(
                        ui.painter(),
                        Rect::from_center_size(rect.center(), Vec2::splat(17.0)),
                        icon,
                        fg,
                    );
                    if resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(label)
                        .clicked()
                    {
                        cx.act(Action::SetKind(kind));
                    }
                }
            });
        });
}
