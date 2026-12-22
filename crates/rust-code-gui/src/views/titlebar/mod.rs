mod navigation;
mod preview_tabs;
mod window_controls;

use eframe::egui::{
    Align, Color32, Frame, Id, Layout, Panel, PointerButton, Pos2, Rect, Sense, Stroke, Ui,
    UiBuilder, Vec2, ViewportCommand, pos2,
};

use common::SessionKind;

use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind, View};
use crate::ui::drawer::{Edge, strip};
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::titlebar::navigation::{NAV_BUTTON, NAV_BUTTON_MIN, SEGMENTED_W, navigation};
use crate::views::titlebar::preview_tabs::{latest_process, preview_tabs};
use crate::views::titlebar::window_controls::{CONTROL_W, toggle_maximized, window_controls};

pub const HEIGHT: f32 = 44.0;
const MAC: bool = cfg!(target_os = "macos");

#[derive(Clone, Copy)]
pub struct Widths {
    pub sidebar: f32,
    pub sidebar_fill: Color32,
    pub navigation: f32,
    pub preview: f32,
    pub details_shown: bool,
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
    let left = strip(bar, Edge::Left, widths.sidebar);
    p.rect_filled(left, 0, widths.sidebar_fill);
    p.rect_filled(bar.with_min_x(left.right()), 0, color::bg());
    if widths.preview > 0.0 {
        p.rect_filled(
            strip(bar, Edge::Right, widths.preview),
            0,
            color::preview_bg(),
        );
    }

    let drag = ui.interact(bar, Id::unique("titlebar-drag"), Sense::click_and_drag());
    if drag.double_clicked() {
        toggle_maximized(ui.ctx());
    } else if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let pad = if MAC { 78.0 } else { 10.0 };
    let around = pad + 3.0 * 2.0 + 14.0 + SEGMENTED_W + 8.0;
    let button = ((widths.navigation - around) / 4.0).clamp(NAV_BUTTON_MIN, NAV_BUTTON);
    let left_w = widths.sidebar.max(around + 4.0 * button);
    let left = Rect::from_min_max(
        pos2(bar.left() + pad, bar.top()),
        pos2(bar.left() + left_w - 8.0, bar.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| navigation(ui, cx, button),
    );

    let controls_w = if MAC { 0.0 } else { 3.0 * CONTROL_W };
    let right_edge = bar.right() - widths.preview.max(controls_w);

    let line = Stroke::new(1.0, color::border());
    p.vline(bar.left() + left_w - 0.5, bar.y_range(), line);
    if widths.preview > 0.0 {
        p.vline(bar.right() - widths.preview + 0.5, bar.y_range(), line);
    }
    p.hline(
        (bar.left() + widths.sidebar)..=bar.right(),
        bar.bottom() - 0.5,
        line,
    );

    let open = match cx.state.view {
        View::Session(id) => cx.store.open.as_ref().filter(|o| o.summary.id == id),
        View::NewSession => None,
    };
    if let Some(open) = open {
        let middle = Rect::from_min_max(
            pos2(bar.left() + left_w + 14.0, bar.top()),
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
        if widths.preview > 40.0 && open.summary.kind == SessionKind::Code {
            let tabs_rect = Rect::from_min_max(
                pos2(bar.right() - widths.preview + 8.0, bar.top()),
                pos2(bar.right() - controls_w - 6.0, bar.bottom()),
            );
            if tabs_rect.width() > 40.0 {
                preview_tabs(ui, cx, open, tabs_rect);
            }
        }
    }

    if !MAC {
        let controls = Rect::from_min_max(pos2(bar.right() - controls_w, bar.top()), bar.max);
        window_controls(ui, controls);
    }
}

fn session_header(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, details_shown: bool) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let code = open.summary.kind == SessionKind::Code;
    let buttons = if code { 4.0 * 34.0 } else { 34.0 };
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
    ui.add(IconButton::new(Icon::Dots, "Session options").size(30.0, 16.0));

    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if !code {
            ui.add(IconButton::new(Icon::Share, "Share").size(32.0, 17.0));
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
    });
}
