mod overlay;

use std::ptr::{null, null_mut};

use eframe::egui::{Pos2, Rect, pos2};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, MONITOR_DEFAULTTONULL, MonitorFromRect,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, FindWindowExW, GW_HWNDPREV, GWL_EXSTYLE, GetCursorPos,
    GetWindow, GetWindowLongW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SPI_GETWORKAREA, SystemParametersInfoW, WS_EX_LAYERED, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TRANSPARENT,
};

pub use overlay::{Overlay, floating};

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

fn cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    let (value, size) = ((&raw mut cloaked).cast(), size_of_val(&cloaked) as u32);
    let ok = unsafe { DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as _, value, size) };
    ok == 0 && cloaked != 0
}

fn visible_bounds(hwnd: HWND) -> Option<Rect> {
    let mut r = EMPTY;
    let (value, size) = ((&raw mut r).cast(), size_of_val(&r) as u32);
    let ok = unsafe { DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as _, value, size) };
    (ok == 0).then(|| {
        Rect::from_min_max(
            pos2(r.left as f32, r.top as f32),
            pos2(r.right as f32, r.bottom as f32),
        )
    })
}

fn hides_what_is_below(hwnd: HWND) -> bool {
    let see_through = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP;
    let (shown, minimized, style) = unsafe {
        (
            IsWindowVisible(hwnd) != 0,
            IsIconic(hwnd) != 0,
            GetWindowLongW(hwnd, GWL_EXSTYLE),
        )
    };
    shown && !minimized && style & see_through as i32 == 0 && !cloaked(hwnd)
}

pub fn is_covered(title: &str) -> bool {
    let window = own_window(title);
    if window.is_null() {
        return false;
    }
    if cloaked(window) {
        return true;
    }
    let Some(bounds) = visible_bounds(window) else {
        return false;
    };
    let mut above = window;
    loop {
        above = unsafe { GetWindow(above, GW_HWNDPREV) };
        if above.is_null() {
            return false;
        }
        let covers = |other: Rect| other.contains_rect(bounds);
        if hides_what_is_below(above) && visible_bounds(above).is_some_and(covers) {
            return true;
        }
    }
}

pub fn can_float() -> bool {
    true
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
