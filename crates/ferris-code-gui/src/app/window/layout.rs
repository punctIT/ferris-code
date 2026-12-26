use eframe::egui::{self, Align2, CentralPanel, Id, Rect, RichText, UiBuilder, vec2};

use common::SessionKind;

use crate::app::FerrisCodeApp;
use crate::app::window::panels::{Fit, Openness, Panels, details_shown};
use crate::app::window::window_edges;
use crate::state::View;
use crate::state::side_panels::panels::{DETAILS, PREVIEW, PanelSize, SIDEBAR};
use crate::ui::motion;
use crate::ui::surfaces::drawer::{self, Drawer, Edge, Handle, Padding, Pull};
use crate::ui::surfaces::floating_card::{AROUND, FloatingCard};
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::views::frame::titlebar::{self, Widths};
use crate::views::frame::{connection, sidebar};
use crate::views::popups::{copy_menu, dialogs, notices, search};
use crate::views::session::conversation;
use crate::views::side_panels::{details, preview};
use crate::views::{ViewContext, home, settings, workspaces};

const SIDEBAR_GLASS: f32 = 0.5;
const CONTENT_PACE: f32 = 3.0;

impl FerrisCodeApp {
    pub(in crate::app) fn main_window(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut actions = Vec::new();
        self.shortcuts(ctx, &mut actions);
        let time = ctx.input(|i| i.time);
        if ctx.input(|i| !i.events.is_empty() || i.pointer.is_moving()) {
            self.state.last_input = time;
        }
        let edge_cursor = window_edges(ctx);
        let mut cx = ViewContext {
            store: &self.store,
            state: &mut self.state,
            actions: &mut actions,
            time,
        };

        let reduce = cx.state.reduce_motion;
        let shown = cx.store.open.as_ref();
        let shown = shown.filter(|o| cx.state.view == View::Session(o.summary.id));
        let code = shown.filter(|o| o.summary.kind == SessionKind::Code);
        let preview_shown = cx.state.preview.open
            && shown.is_some_and(|o| cx.state.preview.active_of(o.summary.id).is_some());
        let window = ctx.content_rect().width();
        let details_shown = code.is_some() && details_shown(window, cx.state, preview_shown);
        let slide = |id, open| motion::openness(ctx, Id::unique(id), open, reduce);
        let covers = preview_shown && cx.state.preview.whole_window;
        let whole = slide("anim-whole-panel", covers);
        let open = Openness {
            sidebar: slide("anim-sidebar", cx.state.sidebar.open) * (1.0 - whole),
            details: slide("anim-details", details_shown) * (1.0 - whole),
            preview: slide("anim-preview", preview_shown),
            whole,
        };
        let details_shown = details_shown && whole == 0.0;
        let panels = Panels::arrange(window, cx.state, &open);

        let at_home = cx.state.view == View::NewSession;
        let presence = motion::presence(ctx, Id::unique("anim-scenery"), at_home, reduce);
        let arrived = if at_home { presence } else { 1.0 - presence };
        let scenery = motion::eased(presence);
        let hush = dialogs::openness(ctx, &cx);
        let asked = search::openness(ctx, &cx).max(settings::openness(ctx, &cx));
        let calm = glass::behind(hush.max(asked));
        let sidebar_width = drawer::shown_width(panels.sidebar.width, open.sidebar);
        if scenery > 0.0 {
            let mut stage = ctx.content_rect();
            stage.min += vec2(sidebar_width, titlebar::HEIGHT);
            let look = home::Look {
                presence: scenery,
                hush,
            };
            home::scenery(ui, &cx, stage, look);
        } else {
            ui.painter().rect_filled(ctx.content_rect(), 0, color::bg());
        }
        let whole = ctx.content_rect();
        let sidebar_card =
            FloatingCard::new(Edge::Left, whole, sidebar_width, panels.sidebar.width);
        if sidebar_width > 0.0 {
            let fill = color::sidebar().gamma_multiply(1.0 - scenery * SIDEBAR_GLASS);
            sidebar_card.paint(ui.painter(), fill);
        }

        let below = whole.with_min_y(whole.top() + titlebar::HEIGHT);
        let preview_width = drawer::shown_width(panels.preview.width, open.preview);
        let preview_card =
            FloatingCard::new(Edge::Right, below, preview_width, panels.preview.width);
        if preview_width > 0.0 {
            preview_card.paint(ui.painter(), color::preview_bg());
        }
        let beside = below.with_max_x(below.right() - preview_width);
        let details_width = drawer::shown_width(panels.details.width, open.details);
        let details_card =
            FloatingCard::new(Edge::Right, beside, details_width, panels.details.width);
        if details_width > 0.0 {
            details_card.paint(ui.painter(), color::sidebar());
        }

        ui.multiply_opacity(calm);
        let widths = Widths {
            sidebar: sidebar_width,
            navigation: panels.sidebar.width,
            floating: open.sidebar,
            details_shown,
            fill: color::bg().gamma_multiply(1.0 - scenery),
            line: color::border().gamma_multiply(1.0 - scenery),
        };
        titlebar::show(ui, &mut cx, widths);

        Drawer {
            id: "sidebar",
            edge: Edge::Left,
            width: panels.sidebar.width,
            padding: Padding(AROUND + 8.0, 8.0, 6.0 + AROUND, AROUND + 8.0),
        }
        .show(ui, open.sidebar, |ui| sidebar::show(ui, &mut cx));
        titlebar::corner(ui, &mut cx, widths);

        Drawer {
            id: "preview",
            edge: Edge::Right,
            width: panels.preview.width,
            padding: Padding(1.0, AROUND + 1.0, AROUND, AROUND + 8.0),
        }
        .show(ui, open.preview, |ui| {
            if let Some(session) = shown {
                preview::show(ui, &mut cx, session);
            }
        });

        Drawer {
            id: "details",
            edge: Edge::Right,
            width: panels.details.width,
            padding: Padding(8.0, AROUND + 8.0, AROUND + 4.0, AROUND + 8.0),
        }
        .show(ui, open.details, |ui| {
            if let Some(session) = code {
                details::show(ui, &mut cx, session);
            }
        });

        let beside_a_card = open.details.max(open.preview) * AROUND / 2.0;
        let center = CentralPanel::no_frame();
        center.show(ui, |ui| {
            if open.whole > 0.0 {
                return;
            }
            let room = ui.max_rect();
            let room = room.with_max_x(room.right() - beside_a_card);
            let ui = &mut ui.new_child(UiBuilder::new().max_rect(room));
            ui.multiply_opacity((arrived * CONTENT_PACE).min(1.0));
            match cx.state.view {
                View::NewSession => {
                    ui.multiply_opacity(1.0 - hush);
                    home::show(ui, &mut cx);
                }
                View::Workspaces => {
                    connection::room_for_notice(ui, &cx);
                    workspaces::show(ui, &mut cx);
                }
                View::Session(id) => {
                    connection::room_for_notice(ui, &cx);
                    conversation::show(ui, &mut cx, id);
                }
            }
        });

        let grip = handle("Resize the sidebar", Edge::Left, &SIDEBAR, panels.sidebar);
        if let Some(pull) = resize(ui, whole, &grip, panels.sidebar, open.sidebar) {
            cx.state.sidebar.width = pull.width;
            cx.state.sidebar.open = pull.open;
        }
        let grip = handle("Resize the details", Edge::Right, &DETAILS, panels.details);
        if let Some(pull) = resize(ui, beside, &grip, panels.details, open.details) {
            cx.state.details.width = pull.width;
            cx.state.details.open = pull.open;
        }
        let grip = handle("Resize the preview", Edge::Right, &PREVIEW, panels.preview);
        if let Some(pull) = resize(ui, below, &grip, panels.preview, open.preview - open.whole) {
            cx.state.preview.width = pull.width;
            cx.state.preview.open = pull.open;
        }

        copy_menu::show(ctx, &mut cx);
        settings::show(ctx, &mut cx);
        search::show(ctx, &mut cx);
        dialogs::show(ctx, &mut cx);
        connection::notice(ctx, &cx);
        let toast = error_toast(ctx, cx.store.error.as_deref());
        notices::show(ctx, &cx, toast);
        if let Some(cursor) = edge_cursor {
            ctx.set_cursor_icon(cursor);
        }

        self.handle(ctx, actions);
        self.keep_only_shown_files();
        self.open_the_shown_agent();
        self.read_earlier_messages(ctx);
        self.read_servers_of_a_new_folder();
    }
}

fn handle(label: &'static str, edge: Edge, size: &PanelSize, fit: Fit) -> Handle {
    Handle {
        label,
        edge,
        usual: size.usual,
        limits: size.min..=fit.most,
    }
}

fn resize(ui: &mut egui::Ui, room: Rect, handle: &Handle, fit: Fit, open: f32) -> Option<Pull> {
    let is_open = open >= 1.0;
    if !is_open && !handle.is_held(ui) {
        return None;
    }
    let card = FloatingCard::new(handle.edge, room, fit.width, fit.width);
    handle.show(ui, card.straight_part(), is_open)
}

fn error_toast(ctx: &egui::Context, error: Option<&str>) -> f32 {
    let Some(error) = error else {
        return 0.0;
    };
    egui::Area::new(egui::Id::unique("error-toast"))
        .anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0])
        .show(ctx, |ui| {
            glass::menu().show(ui, |ui| {
                ui.set_max_width(360.0);
                ui.label(
                    RichText::new(error)
                        .font(theme::sans(13.0))
                        .color(color::red()),
                );
            });
        })
        .response
        .rect
        .height()
}
