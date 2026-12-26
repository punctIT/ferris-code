mod layout;
pub(super) mod panels;

use std::sync::atomic::Ordering;

use eframe::egui::{self, CursorIcon, ResizeDirection, ViewportCommand};

use crate::app::FerrisCodeApp;
use crate::app::startup::APP_NAME;
use crate::platform::desktop::tray::{Tray, TrayCommand};
use crate::platform::screen;
use crate::state::View;
use crate::ui::motion::frame_pacing;

const LOOK_AGAIN: f64 = 0.5;

#[derive(Default)]
pub(super) struct Cover {
    looked: f64,
    covered: bool,
}

impl FerrisCodeApp {
    pub(super) fn pace(&mut self, ctx: &egui::Context) {
        let ceiling = if self.in_front(ctx) {
            f32::INFINITY
        } else if self.is_covered(ctx) {
            frame_pacing::RARE
        } else {
            frame_pacing::QUIET
        };
        frame_pacing::at_most(ctx, ceiling);
    }

    fn is_covered(&mut self, ctx: &egui::Context) -> bool {
        let now = ctx.input(|i| i.time);
        if now - self.cover.looked >= LOOK_AGAIN {
            self.cover = Cover {
                looked: now,
                covered: screen::is_covered(APP_NAME),
            };
        }
        self.cover.covered
    }

    pub(super) fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        self.write_settings(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        if self.hidden {
            self.hidden = false;
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        }
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        }
        bring_on_screen(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    pub(super) fn shell(&mut self, ctx: &egui::Context) {
        let mut show = self.woken.swap(false, Ordering::Relaxed);
        show |= self.desktop.take_open_request();
        show |= self.open_from_notice();
        let commands = self.tray.as_ref().map(Tray::poll).unwrap_or_default();
        for command in commands {
            match command {
                TrayCommand::Show => show = true,
                TrayCommand::NewSession => {
                    show = true;
                    self.state.navigate(View::NewSession);
                }
                TrayCommand::DesktopFerris(on) => self.state.prefs.desktop_ferris = on,
                TrayCommand::Quit => self.quit(ctx),
            }
        }
        let to_tray = self.tray.is_some() && self.state.prefs.close_to_tray;
        let closing = ctx.input(|i| i.viewport().close_requested());
        if closing {
            self.write_settings(ctx);
        }
        if to_tray && !self.quitting && closing {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
            show = false;
        }
        if show && !self.quitting {
            self.show_window(ctx);
        }
        if let Some(tray) = &self.tray {
            tray.sync_desktop_ferris(self.state.prefs.desktop_ferris);
        }
        let pet_waits = self.hidden && self.wants_desktop_ferris() && !self.desktop.is_shown();
        if pet_waits || self.notices_wait_for_window(ctx) {
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        }
    }

    pub(super) fn wants_desktop_ferris(&self) -> bool {
        let prefs = &self.state.prefs;
        self.tray.is_some() && prefs.close_to_tray && prefs.desktop_ferris && screen::can_float()
    }
}

fn bring_on_screen(ctx: &egui::Context) {
    let ppp = ctx.pixels_per_point();
    let (outer, monitor) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
    let Some(outer) = outer else {
        return;
    };
    let outer = egui::Rect::from_min_max(outer.min * ppp, outer.max * ppp);
    let grip = egui::Rect::from_center_size(
        egui::pos2(outer.center().x, outer.top() + 20.0 * ppp),
        egui::vec2(outer.width().min(240.0 * ppp), 24.0 * ppp),
    );
    if screen::on_screen(grip) {
        return;
    }
    let area = screen::work_area(monitor.map(|m| m * ppp));
    let size = outer.size().min(area.size());
    let min = (area.center() - size / 2.0).max(area.min);
    if size != outer.size() {
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size * 0.92 / ppp));
    }
    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(min / ppp));
}

pub(super) fn window_edges(ctx: &egui::Context) -> Option<CursorIcon> {
    const EDGE: f32 = 5.0;
    if cfg!(target_os = "macos") || ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return None;
    }
    let screen = ctx.content_rect();
    let pos = ctx.input(|i| i.pointer.hover_pos())?;
    let left = pos.x - screen.left() <= EDGE;
    let right = screen.right() - pos.x <= EDGE;
    let top = pos.y - screen.top() <= EDGE;
    let bottom = screen.bottom() - pos.y <= EDGE;
    use CursorIcon as C;
    use ResizeDirection as D;
    let (dir, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNorthWest),
        (_, true, true, _) => (D::NorthEast, C::ResizeNorthEast),
        (true, _, _, true) => (D::SouthWest, C::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, C::ResizeSouthEast),
        (true, ..) => (D::West, C::ResizeWest),
        (_, true, ..) => (D::East, C::ResizeEast),
        (_, _, true, _) => (D::North, C::ResizeNorth),
        (.., true) => (D::South, C::ResizeSouth),
        _ => return None,
    };
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
    Some(cursor)
}
