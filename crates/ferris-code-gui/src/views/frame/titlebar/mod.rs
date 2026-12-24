mod navigation;
mod window_controls;

use eframe::egui::{
    Align, Color32, Frame, Id, Layout, Panel, PointerButton, Pos2, Rect, Sense, Stroke, Ui,
    UiBuilder, Vec2, ViewportCommand, pos2,
};

use common::{ProcessId, SessionKind};

use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind, View};
use crate::ui::icons::Icon;
use crate::ui::surfaces::floating_card::AROUND;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::frame::titlebar::navigation::{
    NAV_BUTTON, NAV_BUTTON_MIN, SEGMENTED_W, navigation,
};
use crate::views::frame::titlebar::window_controls::{
    CONTROL_W, toggle_maximized, window_controls,
};
use crate::views::shared::menus::session_menu;

pub const HEIGHT: f32 = 44.0;
const MAC: bool = cfg!(target_os = "macos");

#[derive(Clone, Copy)]
pub struct Widths {
    pub sidebar: f32,
    pub navigation: f32,
    pub floating: f32,
    pub details_shown: bool,
    pub fill: Color32,
    pub line: Color32,
}

struct Corner {
    left: f32,
    right: f32,
    lowered: f32,
    button: f32,
}

impl Corner {
    fn of(widths: &Widths) -> Self {
        let lowered = AROUND * widths.floating;
        let left = if MAC { 78.0 } else { 10.0 + lowered };
        let around = left + 3.0 * 2.0 + 14.0 + SEGMENTED_W + 8.0;
        let button = ((widths.navigation - around) / 4.0).clamp(NAV_BUTTON_MIN, NAV_BUTTON);
        Self {
            left,
            right: widths.sidebar.max(around + 4.0 * button),
            lowered,
            button,
        }
    }
}

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, widths: Widths) {
    Panel::top("titlebar")
        .exact_size(HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new())
        .show(ui, |ui| bar(ui, cx, widths));
}

fn bar(ui: &mut Ui, cx: &mut ViewContext<'_>, widths: Widths) {
    let bar = ui.max_rect();
    let p = ui.painter().clone();
    let beside = bar.with_min_x(bar.left() + widths.sidebar);
    p.rect_filled(beside, 0, widths.fill);

    let drag = ui.interact(bar, Id::unique("titlebar-drag"), Sense::click_and_drag());
    if drag.double_clicked() {
        toggle_maximized(ui.ctx());
    } else if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let corner = Corner::of(&widths);
    let controls_w = if MAC { 0.0 } else { 3.0 * CONTROL_W };
    let right_edge = bar.right() - controls_w;

    let line = Stroke::new(1.0, widths.line);
    p.hline(
        (beside.left() + corner.lowered)..=bar.right(),
        bar.bottom() - 0.5,
        line,
    );

    let open = match cx.state.view {
        View::Session(id) => cx.store.open.as_ref().filter(|o| o.summary.id == id),
        View::NewSession | View::Workspaces => None,
    };
    if let Some(open) = open {
        let middle = Rect::from_min_max(
            pos2(bar.left() + corner.right + 14.0, bar.top()),
            pos2(right_edge - 8.0, bar.bottom()),
        );
        if middle.width() > 60.0 {
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(middle)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| session_header(ui, cx, open, widths.details_shown),
            );
        }
    }

    if !MAC {
        let controls = Rect::from_min_max(pos2(bar.right() - controls_w, bar.top()), bar.max);
        window_controls(ui, controls);
    }
}

pub fn corner(ui: &mut Ui, cx: &mut ViewContext<'_>, widths: Widths) {
    let window = ui.ctx().content_rect();
    let corner = Corner::of(&widths);
    let area = Rect::from_min_max(
        pos2(window.left() + corner.left, window.top() + corner.lowered),
        pos2(
            window.left() + corner.right - 8.0,
            window.top() + corner.lowered + HEIGHT,
        ),
    );
    let place = UiBuilder::new()
        .max_rect(area)
        .layout(Layout::left_to_right(Align::Center));
    navigation(&mut ui.new_child(place), cx, corner.button);
}

fn latest_process(open: &OpenSession) -> Option<ProcessId> {
    let list = &open.details.processes;
    list.iter()
        .find(|p| p.status.is_running())
        .or(list.first())
        .map(|p| p.id)
}

fn session_header(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, details_shown: bool) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let code = open.summary.kind == SessionKind::Code;
    let workspace = open.summary.workspace.as_ref();
    let in_git = code && workspace.is_some_and(|workspace| workspace.branch.is_some());
    let has_asides = !cx.store.asides(open.summary.id).is_empty();
    let buttons = match (code, in_git) {
        (false, _) if !has_asides => 0.0,
        (false, _) => 34.0,
        (true, false) => 4.0 * 34.0,
        (true, true) => 5.0 * 34.0,
    };
    let title_max = (ui.available_width() - buttons - 40.0).max(30.0);
    let galley = widgets::truncated(
        ui.painter(),
        &open.summary.title,
        theme::medium(14.5),
        color::text(),
        title_max,
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x, 30.0), Sense::hover());
    ui.painter().galley(
        Pos2::new(rect.left(), rect.center().y - galley.size().y / 2.0),
        galley,
        color::text(),
    );
    let options = ui.add(IconButton::new(Icon::Dots, "Session options").size(30.0, 16.0));
    let menu = Id::unique("session-header-menu");
    session_menu::on_click(&options, menu, cx, &open.summary);

    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if !code && !has_asides {
            return;
        }
        let preview_open =
            cx.state.preview.open && cx.state.preview.active_of(open.summary.id).is_some();
        if ui
            .add(
                IconButton::new(Icon::PanelRight, "Preview")
                    .size(32.0, 17.0)
                    .active(preview_open),
            )
            .clicked()
        {
            cx.act(Action::TogglePreview);
        }
        if !code {
            return;
        }
        if ui
            .add(
                IconButton::new(Icon::List, "Session details")
                    .size(32.0, 17.0)
                    .active(details_shown),
            )
            .clicked()
        {
            cx.act(Action::ToggleDetails);
        }
        let process = latest_process(open);
        let terminal = ui.add_enabled(
            process.is_some(),
            IconButton::new(Icon::Terminal, "Command output").size(32.0, 17.0),
        );
        if terminal.clicked()
            && let Some(id) = process
        {
            cx.act(Action::OpenPreview(PreviewKind::Process(id)));
        }
        if ui
            .add(IconButton::new(Icon::Diff, "All changes").size(32.0, 17.0))
            .clicked()
        {
            cx.act(Action::OpenPreview(PreviewKind::Changes));
        }
        if in_git {
            let button = IconButton::new(Icon::Branch, "Commit, push…").size(32.0, 17.0);
            if ui.add(button).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::Git));
            }
        }
    });
}
