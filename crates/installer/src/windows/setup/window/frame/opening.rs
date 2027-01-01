use std::cell::RefCell;
use std::mem::size_of;
use std::ptr::from_ref;

use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CreateWindowExW, LoadIconW, RegisterClassW, SPI_GETCLIENTAREAANIMATION,
    SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, SetForegroundWindow, SetTimer,
    SetWindowPos, ShowWindow, SystemParametersInfoW, WINDOW_EX_STYLE, WNDCLASSW, WS_CAPTION,
    WS_MINIMIZEBOX, WS_SYSMENU,
};
use windows::core::{BOOL, HSTRING, PCWSTR, Result, w};

use crate::windows::setup::window::frame::events::heard;
use crate::windows::setup::window::frame::{USUAL_DPI, Window};
use crate::windows::setup::window::shapes::{HEIGHT, WIDTH};

const CLASS: PCWSTR = w!("ferris-code-setup");
const ICON: PCWSTR = PCWSTR(1 as _);
const TIMER: usize = 1;
const FRAME: u32 = 33;

pub(super) unsafe fn open(window: &RefCell<Window<'_>>, title: &str) -> Result<()> {
    unsafe {
        let program: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(heard),
            hInstance: program,
            hIcon: LoadIconW(Some(program), ICON).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        });
        let handle = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASS,
            &HSTRING::from(title),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            WIDTH as i32,
            HEIGHT as i32,
            None,
            None,
            Some(program),
            Some(from_ref(window).cast()),
        )?;
        dress(handle);
        center(handle);
        SetTimer(Some(handle), TIMER, FRAME, None);
        let _ = ShowWindow(handle, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(handle);
        Ok(())
    }
}

unsafe fn dress(handle: HWND) {
    let (round, dark) = (DWMWCP_ROUND, BOOL::from(true));
    let edge = MARGINS {
        cyBottomHeight: 1,
        ..Default::default()
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            handle,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            from_ref(&round).cast(),
            size_of_val(&round) as u32,
        );
        let _ = DwmSetWindowAttribute(
            handle,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            from_ref(&dark).cast(),
            size_of_val(&dark) as u32,
        );
        let _ = DwmExtendFrameIntoClientArea(handle, &edge);
    }
}

unsafe fn center(handle: HWND) {
    let mut about = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let monitor = MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(monitor, &mut about);
        let scale = GetDpiForWindow(handle) as f32 / USUAL_DPI;
        let size = [WIDTH, HEIGHT].map(|side| (side * scale).round() as i32);
        let free = about.rcWork;
        let left = free.left + (free.right - free.left - size[0]) / 2;
        let top = free.top + (free.bottom - free.top - size[1]) / 2;
        let how = SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        let _ = SetWindowPos(handle, None, left, top, size[0], size[1], how);
    }
}

pub(super) fn moves() -> bool {
    let mut moves = BOOL::from(true);
    let answer = Some((&raw mut moves).cast());
    let known =
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, answer, Default::default()) };
    known.is_err() || moves.as_bool()
}
