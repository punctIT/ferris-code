use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRoundRectRgn, DeleteObject, HRGN, RGN_DIFF, SetWindowRgn,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GW_CHILD, GetForegroundWindow, GetWindow,
    HWND_TOP, RegisterClassW, SW_HIDE, SW_SHOWNA, SWP_NOACTIVATE, SetWindowPos, ShowWindow,
    WINDOW_EX_STYLE, WM_SETFOCUS, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN,
};
use windows::core::{PCWSTR, Result, w};

use crate::platform::web::{Area, Place};

const CLASS: PCWSTR = w!("ferris-code web page");

pub(super) struct Pane {
    pub(super) window: HWND,
    parent: HWND,
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message == WM_SETFOCUS
            && let Ok(page) = GetWindow(window, GW_CHILD)
        {
            let _ = SetFocus(Some(page));
        }
        DefWindowProcW(window, message, wparam, lparam)
    }
}

fn round(area: Area, by: i32) -> HRGN {
    let Area {
        left,
        top,
        right,
        bottom,
    } = area;
    unsafe { CreateRoundRectRgn(left, top, right + 1, bottom + 1, 2 * by, 2 * by) }
}

fn past_the_edge(covered: Area, page: Area, by: i32) -> Area {
    let out = |touches: bool| if touches { by } else { 0 };
    Area {
        left: covered.left - out(covered.left <= page.left),
        top: covered.top - out(covered.top <= page.top),
        right: covered.right + out(covered.right >= page.right),
        bottom: covered.bottom + out(covered.bottom >= page.bottom),
    }
}

impl Pane {
    pub(super) fn inside(parent: HWND) -> Result<Self> {
        static REGISTERED: Once = Once::new();
        let program = unsafe { GetModuleHandleW(None)? }.into();
        REGISTERED.call_once(|| {
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: program,
                lpszClassName: CLASS,
                ..Default::default()
            };
            unsafe { RegisterClassW(&raw const class) };
        });
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                CLASS,
                None,
                WS_CHILD | WS_CLIPCHILDREN,
                0,
                0,
                0,
                0,
                Some(parent),
                None,
                Some(program),
                None,
            )?
        };
        Ok(Self { window, parent })
    }

    pub(super) fn put(&self, place: &Place) {
        let Area {
            left,
            top,
            right,
            bottom,
        } = place.area;
        let (width, height) = (right - left, bottom - top);
        let inside = |area: Area| Area {
            left: area.left - left,
            top: area.top - top,
            right: area.right - left,
            bottom: area.bottom - top,
        };
        unsafe {
            let shape = round(inside(place.area), place.rounding);
            for covered in &place.covered {
                let covered = past_the_edge(*covered, place.area, place.rounding);
                let hole = round(inside(covered), place.rounding);
                CombineRgn(Some(shape), Some(shape), Some(hole), RGN_DIFF);
                let _ = DeleteObject(hole.into());
            }
            SetWindowRgn(self.window, Some(shape), true);
            let _ = SetWindowPos(
                self.window,
                Some(HWND_TOP),
                left,
                top,
                width,
                height,
                SWP_NOACTIVATE,
            );
        }
    }

    pub(super) fn show(&self) {
        let _ = unsafe { ShowWindow(self.window, SW_SHOWNA) };
    }

    pub(super) fn hide(&self) {
        let _ = unsafe { ShowWindow(self.window, SW_HIDE) };
    }

    pub(super) fn give_focus_back(&self) {
        let _ = unsafe { SetFocus(Some(self.parent)) };
    }

    pub(super) fn is_in_front(&self) -> bool {
        unsafe { GetForegroundWindow() == self.parent }
    }

    pub(super) fn remove(&self) {
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(left: i32, top: i32, right: i32, bottom: i32) -> Area {
        Area {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn a_menu_that_starts_above_the_page_has_no_corners_at_its_edge() {
        let page = area(100, 50, 500, 900);
        let menu = area(200, 50, 400, 90);
        assert_eq!(past_the_edge(menu, page, 8), area(200, 42, 400, 90));
        let inside = area(200, 60, 400, 90);
        assert_eq!(past_the_edge(inside, page, 8), inside);
        assert_eq!(past_the_edge(page, page, 8), area(92, 42, 508, 908));
    }
}
