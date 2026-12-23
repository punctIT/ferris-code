use eframe::egui::{
    Align, CursorIcon, Layout, Popup, Rect, Role, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2,
};

use crate::state::site::Site;
use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind, PreviewTab};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::agents::{FEW, words};

const HEIGHT: f32 = 40.0;
const SIDES: f32 = 7.0;

pub(super) fn tabs(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let line = Stroke::new(1.0, color::border());
    ui.painter().hline(row.x_range(), row.bottom() - 0.5, line);
    let rect = row.shrink2(Vec2::new(SIDES, 0.0));
    let session = open.summary.id;
    let tabs: Vec<PreviewTab> = cx.state.preview.tabs_of(session).cloned().collect();
    let active = cx.state.preview.active_of(session).cloned();
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.x = 4.0;
            let plus_w = 30.0 + 4.0;
            let each =
                ((rect.width() - plus_w) / tabs.len().max(1) as f32 - 4.0).clamp(64.0, 190.0);
            for tab in &tabs {
                preview_tab(ui, cx, open, tab, active.as_ref() == Some(tab), each);
            }
            let plus = ui.add(IconButton::new(Icon::Plus, "Open in preview").size(30.0, 15.0));
            Popup::menu(&plus)
                .frame(widgets::popup_frame())
                .width(280.0)
                .show(|ui| add_menu(ui, cx, open));
        },
    );
}

fn tab_label(open: &OpenSession, site: Option<&Site>, kind: &PreviewKind) -> (Icon, String) {
    match kind {
        PreviewKind::Changes => (Icon::Diff, "Changes".to_owned()),
        PreviewKind::File(path) => (
            Icon::FileCode,
            path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned(),
        ),
        PreviewKind::Plan(id) => (
            Icon::List,
            open.plan(*id)
                .map_or_else(|| "Plan".to_owned(), |plan| plan.call.target.clone()),
        ),
        PreviewKind::Process(id) => (
            Icon::Terminal,
            open.process(*id)
                .map_or_else(|| "Command".to_owned(), |p| p.command.clone()),
        ),
        PreviewKind::Agent(id) => (
            Icon::At,
            open.agent(*id)
                .map_or_else(|| "Agent".to_owned(), |agent| agent.title.clone()),
        ),
        PreviewKind::Agents => (Icon::List, "All agents".to_owned()),
        PreviewKind::Site => (Icon::Globe, site.map(Site::name).unwrap_or_default()),
    }
}

fn preview_tab(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    tab: &PreviewTab,
    active: bool,
    max_w: f32,
) {
    let site = cx.state.preview.sites.get(&tab.session);
    let (icon, label) = tab_label(open, site, &tab.kind);
    let running = match tab.kind {
        PreviewKind::Process(id) => open.process(id).is_some_and(|p| p.status.is_running()),
        PreviewKind::Agent(id) => open.agent(id).is_some_and(|agent| !agent.state.is_over()),
        PreviewKind::Site => site.is_some_and(|site| site.busy),
        PreviewKind::Changes
        | PreviewKind::File(_)
        | PreviewKind::Plan(_)
        | PreviewKind::Agents => false,
    };
    let text_max = max_w - 10.0 - 14.0 - 7.0 - 22.0;
    let galley = widgets::truncated(
        ui.painter(),
        &label,
        theme::sans(13.0),
        color::text(),
        text_max,
    );
    let w = 10.0 + 14.0 + 7.0 + galley.size().x + 4.0 + 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, &label));
    let close_rect = Rect::from_center_size(
        pos2(rect.right() - 13.0, rect.center().y),
        Vec2::splat(20.0),
    );
    let close = ui.interact(close_rect, resp.id.with("close"), Sense::click());
    close.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Close tab"));

    let hovered = resp.hovered() || close.hovered();
    let p = ui.painter();
    if active {
        p.rect_filled(rect, 8, color::surface());
    } else if hovered {
        p.rect_filled(rect, 8, color::tasks_bg());
    }
    let fg = if active || hovered {
        color::text()
    } else {
        color::muted()
    };
    let icon_center = pos2(rect.left() + 10.0 + 7.0, rect.center().y);
    if running {
        widgets::spinner(p, icon_center, 5.5, cx.time, cx.state.reduce_motion);
    } else {
        icons::paint(
            p,
            Rect::from_center_size(icon_center, Vec2::splat(14.0)),
            icon,
            fg,
        );
    }
    p.galley(
        pos2(
            rect.left() + 10.0 + 14.0 + 7.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    if active || hovered {
        if close.hovered() {
            p.rect_filled(close_rect, 5, color::selected());
        }
        icons::paint(p, close_rect.shrink(5.0), Icon::Close, fg);
    }

    if close.clicked() || resp.middle_clicked() {
        cx.act(Action::ClosePreview(tab.clone()));
    } else if resp.clicked() {
        cx.act(Action::OpenPreview(tab.kind.clone()));
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label);
}

fn add_menu(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let d = &open.details;
    if widgets::menu_item(ui, "Web page", None).clicked() {
        cx.act(Action::OpenPreview(PreviewKind::Site));
    }
    widgets::menu_divider(ui);
    if widgets::menu_item(ui, "All changes", Some(&files_note(d.changes.len()))).clicked() {
        cx.act(Action::OpenPreview(PreviewKind::Changes));
    }
    if !d.changes.is_empty() {
        widgets::menu_divider(ui);
        for change in &d.changes {
            let note = format!("+{}", change.added);
            if widgets::menu_item(ui, &change.path, Some(&note)).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::File(change.path.clone())));
            }
        }
    }
    let plans = open.plans();
    if !plans.is_empty() {
        widgets::menu_divider(ui);
        for plan in plans {
            if widgets::menu_item(ui, &plan.call.target, Some("plan")).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::Plan(plan.id)));
            }
        }
    }
    let agents = open.agents();
    if !agents.is_empty() {
        widgets::menu_divider(ui);
        let count = agents.len().to_string();
        if widgets::menu_item(ui, "All agents", Some(&count)).clicked() {
            cx.act(Action::OpenPreview(PreviewKind::Agents));
        }
        for agent in agents.into_iter().take(FEW) {
            let note = words(agent.state).short;
            if widgets::menu_item(ui, &agent.title, Some(note)).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::Agent(agent.session)));
            }
        }
    }
    if !d.processes.is_empty() {
        widgets::menu_divider(ui);
        for process in &d.processes {
            let note = if process.status.is_running() {
                "running"
            } else {
                "done"
            };
            if widgets::menu_item(ui, &process.command, Some(note)).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::Process(process.id)));
            }
        }
    }
}

fn files_note(n: usize) -> String {
    match n {
        0 => "none".to_owned(),
        1 => "1 file".to_owned(),
        n => format!("{n} files"),
    }
}
