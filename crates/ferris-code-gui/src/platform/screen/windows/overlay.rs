use std::ptr::null_mut;

use eframe::egui::{Pos2, Rect, ViewportBuilder};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BLACK_BRUSH, ClientToScreen, CreateRectRgn, FillRect, GetDC, GetStockObject, ReleaseDC,
    SetWindowRgn,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetWindowLongW, GetWindowRect, IsWindow,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongW,
    SetWindowPos, WM_NCACTIVATE, WM_NCPAINT, WS_CAPTION, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TRANSPARENT, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME, WindowFromPoint,
};

use crate::platform::screen::windows::{EMPTY, own_window};

#[derive(Debug, Default)]
pub struct Overlay {
    window: usize,
    shape: (i32, i32, i32),
    fresh: u8,
    tick: u8,
    through: bool,
}

pub fn floating(window: ViewportBuilder) -> ViewportBuilder {
    window
}

impl Overlay {
    pub fn catch_at(&mut self, _: &[Rect]) {}

    pub fn click_through(&mut self, on: bool) -> bool {
        self.through = on;
        let hwnd = self.window as HWND;
        if !hwnd.is_null() && unsafe { IsWindow(hwnd) } != 0 {
            self.apply_style(hwnd);
        }
        true
    }

    pub fn is_on_top_at(&self, px: Pos2) -> bool {
        let point = POINT {
            x: px.x as i32,
            y: px.y as i32,
        };
        let hwnd = unsafe { WindowFromPoint(point) };
        !hwnd.is_null() && hwnd as usize == self.window
    }

    pub fn move_to(&self, px: Pos2) -> bool {
        let hwnd = self.window as HWND;
        if hwnd.is_null() {
            return false;
        }
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe { SetWindowPos(hwnd, null_mut(), px.x as i32, px.y as i32, 0, 0, flags) != 0 }
    }

    pub fn keep(&mut self, title: &str) {
        let mut hwnd = self.window as HWND;
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            hwnd = own_window(title);
            *self = Self {
                window: hwnd as usize,
                through: self.through,
                ..Self::default()
            };
            if hwnd.is_null() {
                return;
            }
            unsafe { SetWindowSubclass(hwnd, Some(frameless), 1, 0) };
            unframe(hwnd);
        }
        strip_frame(hwnd);
        let style = self.apply_style(hwnd);
        let mut client = EMPTY;
        unsafe { GetClientRect(hwnd, &raw mut client) };
        let shape = (style, client.right, client.bottom);
        if shape != self.shape {
            self.shape = shape;
            self.fresh = 4;
            clip_to_client(hwnd);
        }
        self.tick = self.tick.wrapping_add(1);
        if self.fresh > 0 || self.tick.is_multiple_of(128) {
            self.fresh = self.fresh.saturating_sub(1);
            unsafe {
                let dc = GetDC(hwnd);
                if !dc.is_null() {
                    FillRect(dc, &raw const client, GetStockObject(BLACK_BRUSH));
                    ReleaseDC(hwnd, dc);
                }
            }
        }
    }

    fn apply_style(&self, hwnd: HWND) -> i32 {
        let through = (WS_EX_LAYERED | WS_EX_TRANSPARENT) as i32;
        let style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) };
        let mut want = (style | WS_EX_NOACTIVATE as i32) & !through;
        if self.through {
            want |= through;
        }
        if want != style {
            unsafe { SetWindowLongW(hwnd, GWL_EXSTYLE, want) };
        }
        want
    }
}

fn unframe(hwnd: HWND) {
    let corner = DWMWCP_DONOTROUND;
    let border = DWMWA_COLOR_NONE;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as _,
            (&raw const corner).cast(),
            size_of_val(&corner) as u32,
        );
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as _,
            (&raw const border).cast(),
            size_of_val(&border) as u32,
        );
    }
}

unsafe extern "system" fn frameless(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    match msg {
        WM_NCPAINT => 0,
        WM_NCACTIVATE => 1,
        _ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
    }
}

fn strip_frame(hwnd: HWND) {
    let frame = (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as i32;
    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
    if style & frame != 0 {
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            SetWindowLongW(hwnd, GWL_STYLE, style & !frame);
            SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0, flags);
        }
    }
}

fn clip_to_client(hwnd: HWND) {
    let mut outer = EMPTY;
    let mut origin = POINT { x: 0, y: 0 };
    unsafe {
        GetWindowRect(hwnd, &raw mut outer);
        ClientToScreen(hwnd, &raw mut origin);
        let region = CreateRectRgn(
            origin.x - outer.left,
            origin.y - outer.top,
            outer.right - outer.left,
            outer.bottom - outer.top,
        );
        if !region.is_null() {
            SetWindowRgn(hwnd, region, 1);
        }
    }
}
