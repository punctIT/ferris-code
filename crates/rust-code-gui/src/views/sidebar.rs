//! Sidebar-ul: rândurile principale, sesiunile pe grupuri și Settings jos de tot.
//! (Meniul, navigarea și Chat / Code sunt în bara de sus, [`super::titlebar`].)

use eframe::egui::{
    self, Align2, CursorIcon, Frame, Margin, Pos2, Rect, Role, ScrollArea, Sense, Stroke, TextEdit,
    Ui, Vec2, WidgetInfo,
};

use common::{Activity, SessionKind, SessionSummary};

use super::Ctx;
use crate::icons::{self, Icon};
use crate::state::{Action, View};
use crate::store::is_busy;
use crate::theme::{self, color};
use crate::widgets;

pub const WIDTH: f32 = 288.0;

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>) {
    super::gap(ui, 6.0);
    nav(ui, cx);
    if cx.state.search_open {
        search_box(ui, cx);
    }
    super::gap(ui, 12.0);

    let footer_height = 50.0;
    let list_height = (ui.available_height() - footer_height).max(0.0);
    ScrollArea::vertical()
        .id_salt("sidebar-sessions")
        .max_height(list_height)
        .auto_shrink([false, false])
        .show(ui, |ui| sessions(ui, cx));

    footer(ui, cx);
}

fn nav(ui: &mut Ui, cx: &mut Ctx<'_>) {
    ui.spacing_mut().item_spacing.y = 1.0;
    if widgets::nav_row(ui, Icon::Plus, color::ACCENT_TEXT, "New", None).clicked() {
        cx.act(Action::NewSession);
    }
    if widgets::nav_row(ui, Icon::Search, color::SECONDARY, "Search", Some("Ctrl K")).clicked() {
        cx.act(Action::ToggleSearch);
    }
    widgets::nav_row(ui, Icon::Folder, color::SECONDARY, "Workspaces", None)
        .on_hover_text("Workspaces (coming with the service)");
    widgets::nav_row(ui, Icon::Dots, color::SECONDARY, "More", None)
        .on_hover_text("More (coming soon)");
}

fn search_box(ui: &mut Ui, cx: &mut Ctx<'_>) {
    super::gap(ui, 6.0);
    Frame::new()
        .fill(color::SURFACE)
        .stroke(Stroke::new(1.0, color::INPUT_BORDER))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            let id = ui.make_persistent_id("sidebar-search");
            let resp = ui.add(
                TextEdit::singleline(&mut cx.state.search)
                    .id(id)
                    .frame(Frame::NONE)
                    .hint_text("Search sessions")
                    .font(theme::sans(14.0))
                    .desired_width(f32::INFINITY),
            );
            if !resp.has_focus() && cx.state.search.is_empty() && !resp.lost_focus() {
                resp.request_focus();
            }
            if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cx.act(Action::ToggleSearch);
            }
        });
}

/// Grupurile de sesiuni: "pinned" întâi, apoi în ordinea în care apar.
fn groups<'a>(
    list: impl Iterator<Item = &'a SessionSummary>,
    filter: &str,
) -> Vec<(String, Vec<&'a SessionSummary>)> {
    let filter = filter.trim().to_lowercase();
    let mut out: Vec<(String, Vec<&SessionSummary>)> = Vec::new();
    for s in list.filter(|s| filter.is_empty() || s.title.to_lowercase().contains(&filter)) {
        let label = s.group_label();
        match out.iter_mut().find(|(l, _)| *l == label) {
            Some((_, items)) => items.push(s),
            None => out.push((label, vec![s])),
        }
    }
    out.sort_by_key(|(label, _)| label != "pinned");
    out
}

fn sessions(ui: &mut Ui, cx: &mut Ctx<'_>) {
    let active = match cx.state.view {
        View::Session(id) => Some(id),
        View::NewSession => None,
    };
    let groups = groups(cx.store.sessions_of(cx.state.kind), &cx.state.search);
    if groups.is_empty() {
        let text = if cx.state.search.trim().is_empty() {
            "No sessions yet"
        } else {
            "Nothing matches"
        };
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(text)
                .color(color::MUTED)
                .font(theme::sans(13.5)),
        );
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
                if session_row(ui, s, on, cx.time, cx.state.reduce_motion).clicked() {
                    cx.act(Action::OpenSession(s.id));
                }
            }
        }
        ui.add_space(12.0);
    }
}

fn group_header(ui: &mut Ui, label: &str, collapsed: bool) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::mono(12.0), color::MUTED);
    let size = Vec2::new(10.0 + galley.size().x + 5.0 + 11.0 + 10.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::DisclosureTriangle, true, label));
    let fg = if resp.hovered() {
        color::SECONDARY
    } else {
        color::MUTED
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

fn session_row(
    ui: &mut Ui,
    s: &SessionSummary,
    on: bool,
    time: f64,
    reduce: bool,
) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &s.title));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    if on || resp.hovered() {
        p.rect_filled(rect, 8, color::SURFACE);
    }
    if on {
        let bar = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.top() + 11.0),
            Pos2::new(rect.left() + 7.0, rect.bottom() - 11.0),
        );
        p.rect_filled(bar, 2, color::ACCENT);
    }

    let mut x = rect.left() + 14.0;
    if s.pinned {
        let icon = if s.kind == SessionKind::Code {
            Icon::Code
        } else {
            Icon::Chat
        };
        icons::paint(
            p,
            Rect::from_center_size(Pos2::new(x + 7.5, rect.center().y), Vec2::splat(15.0)),
            icon,
            color::SECONDARY,
        );
        x += 15.0 + 10.0;
    }

    // ce e în dreapta: meniul pentru rândul activ, altfel starea sesiunii
    let mut right = rect.right() - 8.0;
    if on {
        icons::paint(
            p,
            Rect::from_center_size(Pos2::new(right - 8.0, rect.center().y), Vec2::splat(16.0)),
            Icon::Dots,
            color::SECONDARY,
        );
        right -= 16.0 + 10.0;
    } else if s.activity == Activity::NeedsInput {
        p.circle_filled(Pos2::new(right - 4.0, rect.center().y), 3.5, color::YELLOW);
        right -= 7.0 + 10.0;
    } else if is_busy(s.activity) {
        widgets::spinner(
            p,
            Pos2::new(right - 6.0, rect.center().y),
            5.0,
            time,
            reduce,
        );
        right -= 12.0 + 10.0;
    }

    let fg = if on { color::TEXT } else { color::TEXT_ROW };
    let galley = widgets::truncated(p, &s.title, theme::sans(14.0), fg, right - x);
    p.galley(
        Pos2::new(x, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );

    let resp = if s.activity == Activity::NeedsInput && !on {
        resp.on_hover_text("Needs your input")
    } else {
        resp
    };
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn footer(ui: &mut Ui, cx: &mut Ctx<'_>) {
    let rect = ui.available_rect_before_wrap();
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0, color::DIVIDER));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let version_width = 64.0;
        ui.allocate_ui(
            Vec2::new(ui.available_width() - version_width, 40.0),
            |ui| {
                if widgets::nav_row(ui, Icon::Settings, color::SECONDARY, "Settings", None)
                    .clicked()
                {
                    cx.act(Action::OpenSettings);
                }
            },
        );
        let (r, _) = ui.allocate_exact_size(Vec2::new(version_width - 8.0, 40.0), Sense::hover());
        ui.painter().text(
            Pos2::new(r.right() - 10.0, r.center().y),
            Align2::RIGHT_CENTER,
            concat!("v", env!("CARGO_PKG_VERSION")),
            theme::mono(12.0),
            color::MUTED,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{SessionId, Workspace};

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
        let g = groups(list.iter(), "");
        let labels: Vec<&str> = g.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["pinned", "rust-code/", "playground/"]);
        assert_eq!(g[1].1.len(), 2);
        assert_eq!(groups(list.iter(), "C").len(), 1);
    }
}
