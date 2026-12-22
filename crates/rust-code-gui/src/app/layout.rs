use eframe::egui::{self, Align2, CentralPanel, Id, Rect, RichText, vec2};

use common::SessionKind;

use crate::app::RustCodeApp;
use crate::app::panels::{Fit, Openness, Panels, details_and_preview_fit, details_have_room};
use crate::app::window::window_edges;
use crate::state::View;
use crate::state::panels::{DETAILS, PREVIEW, PanelSize, SIDEBAR};
use crate::ui::drawer::{self, Drawer, Edge, Handle, Padding};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::titlebar::{self, Widths};
use crate::views::{
    ViewContext, connection, conversation, details, home, preview, search, settings, sidebar,
};

const SIDEBAR_GLASS: f32 = 0.5;
const CONTENT_PACE: f32 = 3.0;

impl RustCodeApp {
    pub(super) fn main_window(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.painter().rect_filled(ctx.content_rect(), 0, color::bg());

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
        let code = cx.store.open.as_ref().filter(|o| {
            cx.state.view == View::Session(o.summary.id) && o.summary.kind == SessionKind::Code
        });
        let preview_shown = cx.state.preview.open
            && code.is_some_and(|o| cx.state.preview.active_of(o.summary.id).is_some());
        let window = ctx.content_rect().width();
        let details_shown = cx.state.details.open
            && code.is_some()
            && details_have_room(window, cx.state, preview_shown);
        let slide = |id, open| motion::openness(ctx, Id::unique(id), open, reduce);
        let open = Openness {
            sidebar: slide("anim-sidebar", cx.state.sidebar.open),
            details: slide("anim-details", details_shown),
            preview: slide("anim-preview", preview_shown),
        };
        let panels = Panels::arrange(window, cx.state, &open);

        let at_home = cx.state.view == View::NewSession;
        let presence = motion::presence(ctx, Id::unique("anim-scenery"), at_home, reduce);
        let arrived = if at_home { presence } else { 1.0 - presence };
        let scenery = motion::eased(presence);
        let sidebar_width = drawer::shown_width(panels.sidebar.width, open.sidebar);
        if scenery > 0.0 {
            let mut stage = ctx.content_rect();
            stage.min += vec2(sidebar_width, titlebar::HEIGHT);
            home::scenery(ui, &cx, stage, scenery);
        }
        let sidebar_fill = color::sidebar().gamma_multiply(1.0 - scenery * SIDEBAR_GLASS);

        titlebar::show(
            ui,
            &mut cx,
            Widths {
                sidebar: sidebar_width,
                sidebar_fill,
                navigation: panels.sidebar.width,
                preview: drawer::shown_width(panels.preview.width, open.preview),
                details_shown,
            },
        );

        let sidebar_rect = Drawer {
            id: "sidebar",
            edge: Edge::Left,
            width: panels.sidebar.width,
            fill: sidebar_fill,
            padding: Padding(8.0, 8.0, 6.0, 8.0),
        }
        .show(ui, open.sidebar, |ui| sidebar::show(ui, &mut cx));

        let preview_rect = Drawer {
            id: "preview",
            edge: Edge::Right,
            width: panels.preview.width,
            fill: color::preview_bg(),
            padding: Padding(0.0, 0.0, 0.0, 0.0),
        }
        .show(ui, open.preview, |ui| {
            if let Some(session) = code {
                preview::show(ui, &mut cx, session);
            }
        });

        let details_rect = Drawer {
            id: "details",
            edge: Edge::Right,
            width: panels.details.width,
            fill: color::bg(),
            padding: Padding(8.0, 8.0, 12.0, 12.0),
        }
        .show(ui, open.details, |ui| {
            if let Some(session) = code {
                details::show(ui, &mut cx, session);
            }
        });

        CentralPanel::no_frame().show(ui, |ui| {
            ui.multiply_opacity((arrived * CONTENT_PACE).min(1.0));
            match cx.state.view {
                View::NewSession => home::show(ui, &mut cx),
                View::Session(id) => {
                    connection::room_for_notice(ui, &cx);
                    conversation::show(ui, &mut cx, id);
                }
            }
        });

        if open.sidebar >= 1.0 {
            let handle = handle("Resize the sidebar", Edge::Left, &SIDEBAR, panels.sidebar);
            resize(ui, sidebar_rect, &handle, &mut cx.state.sidebar.width);
        }
        if open.details >= 1.0 {
            let handle = handle("Resize the details", Edge::Right, &DETAILS, panels.details);
            resize(ui, details_rect, &handle, &mut cx.state.details.width);
        }
        if open.preview >= 1.0 {
            let handle = handle("Resize the preview", Edge::Right, &PREVIEW, panels.preview);
            resize(ui, preview_rect, &handle, &mut cx.state.preview.width);
        }

        settings::show(ctx, &mut cx);
        search::show(ctx, &mut cx);
        connection::notice(ctx, &cx);
        error_toast(ctx, cx.store.error.as_deref());
        if let Some(cursor) = edge_cursor {
            ctx.set_cursor_icon(cursor);
        }

        self.handle(ctx, actions);
    }

    pub(super) fn both_fit(&self, ctx: &egui::Context) -> bool {
        details_and_preview_fit(ctx.content_rect().width(), &self.state)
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

fn resize(ui: &mut egui::Ui, panel: Option<Rect>, handle: &Handle, width: &mut f32) {
    if let Some(wanted) = panel.and_then(|rect| handle.show(ui, rect)) {
        *width = wanted;
    }
}

fn error_toast(ctx: &egui::Context, error: Option<&str>) {
    let Some(error) = error else {
        return;
    };
    egui::Area::new(egui::Id::unique("error-toast"))
        .anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0])
        .show(ctx, |ui| {
            widgets::popup_frame().show(ui, |ui| {
                ui.set_max_width(360.0);
                ui.label(
                    RichText::new(error)
                        .font(theme::sans(13.0))
                        .color(color::red()),
                );
            });
        });
}
