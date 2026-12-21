use eframe::egui::{Pos2, Rect, pos2};

#[derive(Clone, Copy, Debug, Default)]
pub struct Overlay {
    window: usize,
    shape: (i32, i32, i32),
    fresh: u8,
    tick: u8,
    through: bool,
}

impl Overlay {
    pub fn keep(&mut self, title: &str) {
        imp::keep_overlay(self, title);
    }

    pub fn move_to(&self, px: Pos2) -> bool {
        imp::move_overlay(self, px)
    }

    pub fn click_through(&mut self, on: bool) -> bool {
        self.through = on;
        imp::apply_click_through(self)
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod imp {
    use std::ptr::{null, null_mut};

    use eframe::egui::{Pos2, Rect, pos2};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        BLACK_BRUSH, ClientToScreen, CreateRectRgn, DEVMODEW, ENUM_CURRENT_SETTINGS,
        EnumDisplaySettingsW, FillRect, GetDC, GetStockObject, MONITOR_DEFAULTTONULL,
        MonitorFromRect, ReleaseDC, SetWindowRgn,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, FindWindowExW, GWL_EXSTYLE, GWL_STYLE, GetClientRect,
        GetCursorPos, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsWindow,
        SPI_GETWORKAREA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SetWindowLongW, SetWindowPos, SystemParametersInfoW, WM_NCACTIVATE, WM_NCPAINT, WS_CAPTION,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
        WS_SYSMENU, WS_THICKFRAME,
    };

    use super::Overlay;

    const EMPTY: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    fn own_window(title: &str) -> HWND {
        let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
        let me = unsafe { GetCurrentProcessId() };
        let mut after: HWND = null_mut();
        loop {
            let hwnd = unsafe { FindWindowExW(null_mut(), after, null(), title.as_ptr()) };
            if hwnd.is_null() {
                return hwnd;
            }
            let mut owner = 0;
            unsafe { GetWindowThreadProcessId(hwnd, &raw mut owner) };
            if owner == me {
                return hwnd;
            }
            after = hwnd;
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
        let frame =
            (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as i32;
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
        if style & frame != 0 {
            let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            unsafe {
                SetWindowLongW(hwnd, GWL_STYLE, style & !frame);
                SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0, flags);
            }
        }
    }

    fn ex_style(s: &Overlay, hwnd: HWND) -> i32 {
        let through = (WS_EX_LAYERED | WS_EX_TRANSPARENT) as i32;
        let style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) };
        let mut want = (style | WS_EX_NOACTIVATE as i32) & !through;
        if s.through {
            want |= through;
        }
        if want != style {
            unsafe { SetWindowLongW(hwnd, GWL_EXSTYLE, want) };
        }
        want
    }

    pub fn apply_click_through(s: &Overlay) -> bool {
        let hwnd = s.window as HWND;
        if !hwnd.is_null() && unsafe { IsWindow(hwnd) } != 0 {
            ex_style(s, hwnd);
        }
        true
    }

    pub fn move_overlay(s: &Overlay, px: Pos2) -> bool {
        let hwnd = s.window as HWND;
        if hwnd.is_null() {
            return false;
        }
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe { SetWindowPos(hwnd, null_mut(), px.x as i32, px.y as i32, 0, 0, flags) != 0 }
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

    pub fn keep_overlay(s: &mut Overlay, title: &str) {
        let mut hwnd = s.window as HWND;
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            hwnd = own_window(title);
            *s = Overlay {
                window: hwnd as usize,
                through: s.through,
                ..Overlay::default()
            };
            if hwnd.is_null() {
                return;
            }
            unsafe { SetWindowSubclass(hwnd, Some(frameless), 1, 0) };
            unframe(hwnd);
        }
        strip_frame(hwnd);
        let style = ex_style(s, hwnd);
        let mut client = EMPTY;
        unsafe { GetClientRect(hwnd, &raw mut client) };
        let shape = (style, client.right, client.bottom);
        if shape != s.shape {
            s.shape = shape;
            s.fresh = 4;
            clip_to_client(hwnd);
        }
        s.tick = s.tick.wrapping_add(1);
        if s.fresh > 0 || s.tick.is_multiple_of(128) {
            s.fresh = s.fresh.saturating_sub(1);
            unsafe {
                let dc = GetDC(hwnd);
                if !dc.is_null() {
                    FillRect(dc, &raw const client, GetStockObject(BLACK_BRUSH));
                    ReleaseDC(hwnd, dc);
                }
            }
        }
    }

    pub fn let_others_take_focus() {
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    }

    pub fn refresh_rate() -> Option<f32> {
        let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
        mode.dmSize = size_of::<DEVMODEW>() as u16;
        let ok = unsafe { EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &raw mut mode) };
        (ok != 0 && mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency as f32)
    }

    pub fn on_screen(r: Rect) -> bool {
        let r = RECT {
            left: r.left() as i32,
            top: r.top() as i32,
            right: r.right() as i32,
            bottom: r.bottom() as i32,
        };
        !unsafe { MonitorFromRect(&raw const r, MONITOR_DEFAULTTONULL) }.is_null()
    }

    pub fn cursor() -> Option<Pos2> {
        let mut p = POINT { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&raw mut p) };
        (ok != 0).then(|| pos2(p.x as f32, p.y as f32))
    }

    pub fn primary_down() -> bool {
        let state = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) };
        state < 0
    }

    pub fn work_area() -> Option<Rect> {
        let mut r = EMPTY;
        let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut r).cast(), 0) };
        (ok != 0 && r.right > r.left && r.bottom > r.top).then(|| {
            Rect::from_min_max(
                pos2(r.left as f32, r.top as f32),
                pos2(r.right as f32, r.bottom as f32),
            )
        })
    }
}

#[cfg(not(windows))]
mod imp {
    use eframe::egui::{Pos2, Rect};

    use super::Overlay;

    pub fn keep_overlay(_: &mut Overlay, _: &str) {}

    pub fn move_overlay(_: &Overlay, _: Pos2) -> bool {
        false
    }

    pub fn apply_click_through(_: &Overlay) -> bool {
        false
    }

    pub fn on_screen(_: Rect) -> bool {
        true
    }

    pub fn let_others_take_focus() {}

    pub fn refresh_rate() -> Option<f32> {
        None
    }

    pub fn cursor() -> Option<Pos2> {
        None
    }

    pub fn primary_down() -> bool {
        false
    }

    pub fn work_area() -> Option<Rect> {
        None
    }
}

pub fn let_others_take_focus() {
    imp::let_others_take_focus();
}

pub fn refresh_rate() -> Option<f32> {
    imp::refresh_rate()
}

pub fn cursor() -> Option<Pos2> {
    imp::cursor()
}

pub fn on_screen(r: Rect) -> bool {
    imp::on_screen(r)
}

pub fn primary_down() -> bool {
    imp::primary_down()
}

pub fn work_area(fallback_size: Option<eframe::egui::Vec2>) -> Rect {
    imp::work_area().unwrap_or_else(|| {
        let size = fallback_size.unwrap_or(eframe::egui::vec2(1920.0, 1080.0));
        Rect::from_min_max(pos2(0.0, 0.0), pos2(size.x, size.y - 48.0))
    })
}
