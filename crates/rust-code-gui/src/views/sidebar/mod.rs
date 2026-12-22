mod session_row;

use eframe::egui::{
    self, CursorIcon, Id, Pos2, Rect, Role, ScrollArea, Sense, Stroke, Ui, Vec2, WidgetInfo,
};

use common::SessionSummary;

use crate::state::{Action, View};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::sidebar::session_row::session_row;
use crate::views::{ViewContext, connection};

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
    for (icon, name) in [(Icon::Folder, "Workspaces"), (Icon::Dots, "More")] {
        if widgets::nav_row(ui, icon, color::secondary(), name, None).clicked() {
            cx.act(Action::NotYet(name));
        }
    }
}

fn groups<'a>(
    list: impl Iterator<Item = &'a SessionSummary>,
) -> Vec<(String, Vec<&'a SessionSummary>)> {
    let mut out: Vec<(String, Vec<&SessionSummary>)> = Vec::new();
    for s in list {
        let label = s.group_label();
        match out.iter_mut().find(|(l, _)| *l == label) {
            Some((_, items)) => items.push(s),
            None => out.push((label, vec![s])),
        }
    }
    out.sort_by_key(|(label, _)| label != "pinned");
    out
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
        View::NewSession => None,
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
    for (label, items) in groups {
        let collapsed = cx.state.collapsed_groups.contains(&label);
        if group_header(ui, &label, collapsed).clicked() {
            cx.act(Action::ToggleGroup(label.clone()));
        }
        if !collapsed {
            ui.spacing_mut().item_spacing.y = 1.0;
            for s in items {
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

fn group_header(ui: &mut Ui, label: &str, collapsed: bool) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::mono(12.0), color::muted());
    let size = Vec2::new(10.0 + galley.size().x + 5.0 + 11.0 + 10.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::DisclosureTriangle, true, label));
    let fg = if resp.hovered() {
        color::secondary()
    } else {
        color::muted()
    };
    let p = ui.painter();
    let text_pos = Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0);
    let text_right = text_pos.x + galley.size().x;
    p.galley(text_pos, galley, fg);
    let chevron = if collapsed {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    icons::paint(
        p,
        Rect::from_center_size(
            Pos2::new(text_right + 5.0 + 5.5, rect.center().y),
            Vec2::splat(11.0),
        ),
        chevron,
        fg,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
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

#[cfg(test)]
mod tests {
    use super::*;
    use common::{Activity, SessionId, SessionKind, Workspace};

    fn s(id: u64, title: &str, pinned: bool, folder: Option<&str>) -> SessionSummary {
        SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Code,
            title: title.into(),
            pinned,
            activity: Activity::Idle,
            workspace: folder.map(|f| Workspace {
                folder: f.into(),
                branch: None,
            }),
            parent: None,
        }
    }

    #[test]
    fn pinned_first_then_by_folder() {
        let list = [
            s(1, "a", false, Some("~/p/rust-code")),
            s(2, "b", true, Some("~/p/rust-code")),
            s(3, "c", false, Some("~/p/playground")),
            s(4, "d", false, Some("~/p/rust-code")),
        ];
        let g = groups(list.iter());
        let labels: Vec<&str> = g.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["pinned", "rust-code/", "playground/"]);
        assert_eq!(g[1].1.len(), 2);
    }
}
