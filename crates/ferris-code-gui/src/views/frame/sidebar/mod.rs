mod group;
pub mod session_row;

use eframe::egui::{self, Id, Pos2, Rect, ScrollArea, Stroke, Ui, Vec2};

use crate::state::{Action, View};
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::frame::connection;
use crate::views::frame::sidebar::group::{groups, header};
use crate::views::frame::sidebar::session_row::session_row;

const STALE: f32 = 0.45;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    widgets::gap(ui, 6.0);
    nav(ui, cx);
    widgets::gap(ui, 12.0);

    let footer_height = 50.0;
    let list_height = (ui.available_height() - footer_height).max(0.0);
    ScrollArea::vertical()
        .id_salt("sidebar-sessions")
        .max_height(list_height)
        .auto_shrink([false, false])
        .show(ui, |ui| sessions(ui, cx));

    footer(ui, cx);
}

fn nav(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ui.spacing_mut().item_spacing.y = 1.0;
    if widgets::nav_row(ui, Icon::Plus, color::accent_text(), "New", None).clicked() {
        cx.act(Action::NewSession);
    }
    if widgets::nav_row(
        ui,
        Icon::Search,
        color::secondary(),
        "Search",
        Some("Ctrl K"),
    )
    .clicked()
    {
        cx.act(Action::ToggleSearch);
    }
    let studio = widgets::nav_row(ui, Icon::Palette, color::secondary(), "Ferris Studio", None);
    if studio.clicked() {
        cx.act(Action::OpenStudio);
    }
    let workspaces = widgets::nav_row(ui, Icon::Folder, color::secondary(), "Workspaces", None);
    if workspaces.clicked() {
        cx.act(Action::OpenWorkspaces);
    }
    if widgets::nav_row(ui, Icon::Dots, color::secondary(), "More", None).clicked() {
        cx.act(Action::NotYet("More"));
    }
}

fn sessions(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let arrived = connection::arrived(ui, cx);
    if arrived < 1.0 {
        placeholder(ui, cx, arrived);
    }
    if !cx.store.ready() {
        return;
    }
    let stale = ui
        .ctx()
        .animate_bool(Id::unique("anim-stale"), !cx.store.online());
    ui.multiply_opacity(arrived * (1.0 - STALE * stale));
    let active = match cx.state.view {
        View::Session(id) => Some(id),
        View::NewSession | View::Workspaces => None,
    };
    let groups = groups(cx.store.sessions_of(cx.state.kind));
    if groups.is_empty() {
        let text = "No sessions yet";
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(text)
                    .color(color::muted())
                    .font(theme::sans(13.5)),
            );
        });
        return;
    }
    for group in groups {
        let collapsed = cx.state.collapsed_groups.contains(group.key());
        header(ui, cx, &group, collapsed);
        if !collapsed {
            ui.spacing_mut().item_spacing.y = 1.0;
            for s in group.sessions {
                let on = active == Some(s.id);
                ui.push_id(s.id.0, |ui| session_row(ui, cx, s, on));
            }
        }
        ui.add_space(12.0);
    }
}

fn placeholder(ui: &Ui, cx: &ViewContext<'_>, arrived: f32) {
    let shimmer = connection::shimmer(cx, arrived);
    let area = ui.available_rect_before_wrap();
    let p = ui.painter();
    let bar = |x: f32, y: f32, width: f32, height: f32| {
        let at = Pos2::new(area.left() + x, area.top() + y - height / 2.0);
        shimmer.bar(p, Rect::from_min_size(at, Vec2::new(width, height)));
    };
    let mut top = 0.0;
    for rows in [&[0.62][..], &[0.74, 0.5, 0.58], &[0.66, 0.54]] {
        bar(10.0, top + 15.0, 62.0, 8.0);
        top += 30.0;
        for share in rows {
            bar(14.0, top + 19.0, (area.width() - 28.0) * share, 11.0);
            top += 39.0;
        }
        top += 12.0;
    }
}

fn footer(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().hline(
        rect.x_range(),
        rect.top(),
        Stroke::new(1.0, color::divider()),
    );
    ui.add_space(8.0);
    if widgets::nav_row(ui, Icon::Settings, color::secondary(), "Settings", None).clicked() {
        cx.act(Action::OpenSettings(None));
    }
}
