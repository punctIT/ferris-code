//! Bara de sus a ferestrei, desenată de aplicație (fără bara de la Windows):
//! meniul și navigarea, Chat / Code, titlul sesiunii cu butoanele panourilor,
//! tab-urile previzualizării și butoanele ferestrei (minimizare, maximizare, închidere).
//!
//! Bara e împărțită ca panourile de sub ea: partea din stânga are culoarea sidebar-ului,
//! partea din dreapta pe a previzualizării, iar granițele se mișcă odată cu ele.

use eframe::egui::{
    self, Align, Color32, CursorIcon, Frame, Id, Layout, Margin, Panel, PointerButton, Popup, Pos2,
    Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, pos2,
    vec2,
};

use common::{ProcessId, SessionKind};

use super::{Ctx, menu_item, popup_frame};
use crate::anim::{Edge, strip};
use crate::icons::{self, Icon};
use crate::state::{Action, PreviewKind, PreviewTab, View};
use crate::store::OpenSession;
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

pub const HEIGHT: f32 = 44.0;

/// Pe macOS butoanele ferestrei sunt cele native, în stânga.
const MAC: bool = cfg!(target_os = "macos");
const CONTROL_W: f32 = 46.0;
const NAV_BUTTON: f32 = 34.0;
const SEGMENTED_W: f32 = 2.0 * 36.0 + 2.0 + 2.0 * 2.0;

/// Lățimile panoului din stânga și ale previzualizării, așa cum se văd acum (animate).
#[derive(Clone, Copy)]
pub struct Widths {
    pub sidebar: f32,
    pub preview: f32,
}

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>, widths: Widths) {
    Panel::top("titlebar")
        .exact_size(HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new())
        .show(ui, |ui| bar(ui, cx, widths));
}

fn bar(ui: &mut Ui, cx: &mut Ctx<'_>, widths: Widths) {
    let bar = ui.max_rect();
    let p = ui.painter().clone();
    p.rect_filled(bar, 0, color::BG);
    if widths.sidebar > 0.0 {
        p.rect_filled(strip(bar, Edge::Left, widths.sidebar), 0, color::SIDEBAR);
    }
    if widths.preview > 0.0 {
        p.rect_filled(
            strip(bar, Edge::Right, widths.preview),
            0,
            color::PREVIEW_BG,
        );
    }

    // trasul de fereastră: pus primul, ca butoanele de deasupra să aibă prioritate
    let drag = ui.interact(bar, Id::unique("titlebar-drag"), Sense::click_and_drag());
    if drag.double_clicked() {
        toggle_maximized(ui.ctx());
    } else if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let pad = if MAC { 78.0 } else { 10.0 };
    let natural = pad + 4.0 * NAV_BUTTON + 3.0 * 2.0 + 14.0 + SEGMENTED_W + 8.0;
    let left_w = widths.sidebar.max(natural);
    let left = Rect::from_min_max(
        pos2(bar.left() + pad, bar.top()),
        pos2(bar.left() + left_w - 8.0, bar.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| navigation(ui, cx),
    );

    let controls_w = if MAC { 0.0 } else { 3.0 * CONTROL_W };
    let right_edge = bar.right() - widths.preview.max(controls_w);

    // linii: granița cu sidebar-ul / meniul, cea cu previzualizarea și cea de jos
    let line = Stroke::new(1.0, color::BORDER);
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
                |ui| session_header(ui, cx, open),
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

fn toggle_maximized(ctx: &egui::Context) {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}

/// Meniul, ascunde / arată sidebar-ul, înapoi / înainte și Chat / Code.
fn navigation(ui: &mut Ui, cx: &mut Ctx<'_>) {
    ui.spacing_mut().item_spacing.x = 2.0;
    let menu = ui.add(IconButton::new(Icon::Menu, "Menu").size(NAV_BUTTON, 18.0));
    Popup::menu(&menu)
        .frame(popup_frame())
        .width(220.0)
        .show(|ui| {
            if menu_item(ui, "New session", Some("Ctrl N")).clicked() {
                cx.act(Action::NewSession);
            }
            if menu_item(ui, "Search", Some("Ctrl K")).clicked() {
                cx.act(Action::ToggleSearch);
            }
            if menu_item(ui, "Settings", Some("Ctrl ,")).clicked() {
                cx.act(Action::OpenSettings);
            }
            widgets::divider(ui, 6.0);
            if menu_item(ui, "Quit", Some("Ctrl Q")).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });

    let sidebar_label = if cx.state.sidebar_open {
        "Hide sidebar (Ctrl B)"
    } else {
        "Show sidebar (Ctrl B)"
    };
    if ui
        .add(IconButton::new(Icon::Sidebar, sidebar_label).size(NAV_BUTTON, 18.0))
        .clicked()
    {
        cx.act(Action::ToggleSidebar);
    }
    for (forward, icon, label, enabled) in [
        (false, Icon::Back, "Back", cx.state.can_go_back()),
        (true, Icon::Forward, "Forward", cx.state.can_go_forward()),
    ] {
        let fg = if enabled {
            color::SECONDARY
        } else {
            color::DISABLED
        };
        if ui
            .add(
                IconButton::new(icon, label)
                    .size(NAV_BUTTON, 18.0)
                    .color(fg),
            )
            .clicked()
            && enabled
        {
            cx.act(Action::History { forward });
        }
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| segmented(ui, cx));
}

/// Butoanele Chat / Code.
fn segmented(ui: &mut Ui, cx: &mut Ctx<'_>) {
    Frame::new()
        .fill(color::SURFACE)
        .stroke(Stroke::new(1.0, color::BORDER))
        .corner_radius(9)
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                let mut items = [
                    (SessionKind::Chat, Icon::Chat, "Chat"),
                    (SessionKind::Code, Icon::Code, "Code"),
                ];
                // suntem aliniați la dreapta, deci rândul se umple de la dreapta la stânga
                if ui.layout().prefer_right_to_left() {
                    items.reverse();
                }
                for (kind, icon, label) in items {
                    let on = cx.state.kind == kind;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
                    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, label));
                    let fill = if on {
                        color::SEGMENT_ON
                    } else if resp.hovered() {
                        color::SELECTED
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, 7, fill);
                    let fg = if on { color::ACCENT_TEXT } else { color::MUTED };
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

/// Titlul sesiunii și, în dreapta, butoanele pentru panouri.
fn session_header(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let code = open.summary.kind == SessionKind::Code;
    let buttons = if code { 4.0 * 34.0 } else { 34.0 };
    let title_max = (ui.available_width() - buttons - 40.0).max(30.0);
    let galley = widgets::truncated(
        ui.painter(),
        &open.summary.title,
        theme::medium(14.5),
        color::TEXT,
        title_max,
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x, 30.0), Sense::hover());
    ui.painter().galley(
        Pos2::new(rect.left(), rect.center().y - galley.size().y / 2.0),
        galley,
        color::TEXT,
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
                    .active(cx.state.details_open),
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

/// Comanda cea mai nouă care rulează; altfel cea mai nouă.
fn latest_process(open: &OpenSession) -> Option<ProcessId> {
    let list = &open.details.processes;
    list.iter()
        .find(|p| p.status.is_running())
        .or(list.first())
        .map(|p| p.id)
}

// ---------- tab-urile previzualizării ----------

fn preview_tabs(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession, rect: Rect) {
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
                .frame(popup_frame())
                .width(280.0)
                .show(|ui| add_menu(ui, cx, open));
        },
    );
}

fn tab_label(open: &OpenSession, kind: &PreviewKind) -> (Icon, String) {
    match kind {
        PreviewKind::Changes => (Icon::Diff, "Changes".to_owned()),
        PreviewKind::File(path) => (
            Icon::FileCode,
            path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned(),
        ),
        PreviewKind::Process(id) => (
            Icon::Terminal,
            open.process(*id)
                .map_or_else(|| "Command".to_owned(), |p| p.command.clone()),
        ),
    }
}

fn preview_tab(
    ui: &mut Ui,
    cx: &mut Ctx<'_>,
    open: &OpenSession,
    tab: &PreviewTab,
    active: bool,
    max_w: f32,
) {
    let (icon, label) = tab_label(open, &tab.kind);
    let running = matches!(tab.kind, PreviewKind::Process(id)
        if open.process(id).is_some_and(|p| p.status.is_running()));
    let text_max = max_w - 10.0 - 14.0 - 7.0 - 22.0;
    let galley = widgets::truncated(
        ui.painter(),
        &label,
        theme::sans(13.0),
        color::TEXT,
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
        p.rect_filled(rect, 8, color::SURFACE);
    } else if hovered {
        p.rect_filled(rect, 8, color::TASKS_BG);
    }
    let fg = if active || hovered {
        color::TEXT
    } else {
        color::MUTED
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
            p.rect_filled(close_rect, 5, color::SELECTED);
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

/// Meniul de la "+": ce se mai poate deschide în previzualizare.
fn add_menu(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    let d = &open.details;
    if menu_item(ui, "All changes", Some(&files_note(d.changes.len()))).clicked() {
        cx.act(Action::OpenPreview(PreviewKind::Changes));
    }
    if !d.changes.is_empty() {
        widgets::divider(ui, 6.0);
        for change in &d.changes {
            let note = format!("+{}", change.added);
            if menu_item(ui, &change.path, Some(&note)).clicked() {
                cx.act(Action::OpenPreview(PreviewKind::File(change.path.clone())));
            }
        }
    }
    if !d.processes.is_empty() {
        widgets::divider(ui, 6.0);
        for process in &d.processes {
            let note = if process.status.is_running() {
                "running"
            } else {
                "done"
            };
            if menu_item(ui, &process.command, Some(note)).clicked() {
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

// ---------- butoanele ferestrei ----------

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

fn window_controls(ui: &mut Ui, rect: Rect) {
    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    for (i, control) in [Control::Minimize, Control::Maximize, Control::Close]
        .into_iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(rect.left() + i as f32 * CONTROL_W, rect.top()),
            vec2(CONTROL_W, rect.height()),
        );
        let label = match control {
            Control::Minimize => "Minimize",
            Control::Maximize if maximized => "Restore",
            Control::Maximize => "Maximize",
            Control::Close => "Close",
        };
        let resp = ui.interact(r, Id::unique(("window-control", i)), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        paint_control(ui, &resp, control, maximized);
        if resp.clicked() {
            let cmd = match control {
                Control::Minimize => ViewportCommand::Minimized(true),
                Control::Maximize => ViewportCommand::Maximized(!maximized),
                Control::Close => ViewportCommand::Close,
            };
            ui.ctx().send_viewport_cmd(cmd);
        }
    }
}

fn paint_control(ui: &Ui, resp: &Response, control: Control, maximized: bool) {
    let p = ui.painter();
    let close = control == Control::Close;
    let pressed = resp.is_pointer_button_down_on();
    if resp.hovered() {
        let bg = match (close, pressed) {
            (true, false) => Color32::from_rgb(0xC4, 0x2B, 0x1C),
            (true, true) => Color32::from_rgb(0x94, 0x23, 0x17),
            (false, false) => Color32::from_white_alpha(14),
            (false, true) => Color32::from_white_alpha(8),
        };
        p.rect_filled(resp.rect, 0, bg);
    }
    let fg = if close && resp.hovered() {
        Color32::WHITE
    } else {
        color::TEXT_ROW
    };
    let stroke = Stroke::new(1.0, fg);
    let c = resp.rect.center();
    let s = 5.0; // jumătate din glif (10 px)
    match control {
        Control::Minimize => {
            p.hline((c.x - s)..=(c.x + s), c.y + 0.5, stroke);
        }
        Control::Maximize if maximized => {
            // două ferestre suprapuse
            let back = Rect::from_min_size(pos2(c.x - s + 2.0, c.y - s), Vec2::splat(8.0));
            let front = Rect::from_min_size(pos2(c.x - s, c.y - s + 2.0), Vec2::splat(8.0));
            p.line_segment([back.left_top(), back.right_top()], stroke);
            p.line_segment([back.right_top(), back.right_bottom()], stroke);
            p.rect_stroke(front, 1, stroke, egui::StrokeKind::Inside);
        }
        Control::Maximize => {
            let r = Rect::from_center_size(c, Vec2::splat(2.0 * s));
            p.rect_stroke(r, 1, stroke, egui::StrokeKind::Inside);
        }
        Control::Close => {
            p.line_segment([pos2(c.x - s, c.y - s), pos2(c.x + s, c.y + s)], stroke);
            p.line_segment([pos2(c.x + s, c.y - s), pos2(c.x - s, c.y + s)], stroke);
        }
    }
}
