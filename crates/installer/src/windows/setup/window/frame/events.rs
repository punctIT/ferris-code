use std::cell::RefCell;
use std::mem::size_of;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{InvalidateRect, ScreenToClient, ValidateRect};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, HTCAPTION,
    HTCLIENT, IDC_ARROW, IDC_HAND, IsIconic, LoadCursorW, PostQuitMessage, SW_MINIMIZE,
    SWP_NOACTIVATE, SWP_NOZORDER, SetCursor, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    ShowWindow, WM_CLOSE, WM_CREATE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT,
    WM_SETCURSOR, WM_TIMER,
};
use windows::core::HSTRING;

use crate::windows::setup::steps::flow::Next;
use crate::windows::setup::window::frame::{After, USUAL_DPI, Window, scaled};
use crate::windows::setup::window::scene::Spot;

pub(super) unsafe extern "system" fn heard(
    handle: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    unsafe {
        if message == WM_CREATE {
            let made = &*(second.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(handle, GWLP_USERDATA, made.lpCreateParams as isize);
        }
        let usual = || DefWindowProcW(handle, message, first, second);
        let window = GetWindowLongPtrW(handle, GWLP_USERDATA) as *const RefCell<Window<'_>>;
        let Some(window) = window.as_ref() else {
            return match message {
                WM_NCCALCSIZE if first.0 != 0 => LRESULT(0),
                _ => usual(),
            };
        };
        let Ok(mut inner) = window.try_borrow_mut() else {
            return usual();
        };
        let after = match message {
            WM_NCCALCSIZE if first.0 != 0 => return LRESULT(0),
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => {
                if inner.paint(handle).is_err() {
                    inner.sheet = None;
                }
                let _ = ValidateRect(Some(handle), None);
                return LRESULT(0);
            }
            WM_TIMER => {
                let next = match inner.scene.page().is_busy() {
                    true => (inner.answer)(None),
                    false => Next::Stay,
                };
                if matches!(next, Next::Stay) {
                    if !IsIconic(handle).as_bool() && !inner.is_still {
                        let _ = InvalidateRect(Some(handle), None, false);
                    }
                    return LRESULT(0);
                }
                inner.follow(next)
            }
            WM_NCHITTEST => {
                let mut point = POINT {
                    x: i32::from(second.0 as i16),
                    y: i32::from((second.0 >> 16) as i16),
                };
                let _ = ScreenToClient(handle, &mut point);
                let inside = LPARAM((point.y as isize) << 16 | (point.x as isize & 0xFFFF));
                let is_free = inner.scene.spot(place(handle, inside)).is_none();
                return LRESULT(if is_free { HTCAPTION } else { HTCLIENT } as isize);
            }
            WM_MOUSEMOVE => {
                let spot = inner.scene.spot(place(handle, second));
                inner.scene.hovered = spot;
                if !inner.is_tracked {
                    let mut leave = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: handle,
                        dwHoverTime: 0,
                    };
                    inner.is_tracked = TrackMouseEvent(&mut leave).is_ok();
                }
                After::Nothing
            }
            WM_MOUSELEAVE => {
                inner.is_tracked = false;
                inner.scene.hovered = None;
                After::Nothing
            }
            WM_SETCURSOR => {
                let is_offer = matches!(inner.scene.hovered, Some(Spot::Offer(_)));
                let shape = if is_offer { IDC_HAND } else { IDC_ARROW };
                SetCursor(LoadCursorW(None, shape).ok());
                return LRESULT(1);
            }
            WM_LBUTTONDOWN => {
                let spot = inner.scene.spot(place(handle, second));
                (inner.scene.held, inner.scene.hovered) = (spot, spot);
                inner.scene.focused = None;
                drop(inner);
                SetCapture(handle);
                let _ = InvalidateRect(Some(handle), None, false);
                return LRESULT(0);
            }
            WM_LBUTTONUP => {
                let spot = inner.scene.spot(place(handle, second));
                let held = inner.scene.held.take();
                let after = match spot.filter(|_| spot == held) {
                    Some(spot) => inner.take(spot),
                    None => After::Nothing,
                };
                drop(inner);
                let _ = ReleaseCapture();
                do_after(handle, after);
                return LRESULT(0);
            }
            WM_KEYDOWN => inner.key(first.0 as u16),
            WM_DPICHANGED => {
                let wanted = *(second.0 as *const RECT);
                drop(inner);
                let how = SWP_NOZORDER | SWP_NOACTIVATE;
                let size = scaled(handle);
                let (width, height) = (size.width as i32, size.height as i32);
                let _ = SetWindowPos(handle, None, wanted.left, wanted.top, width, height, how);
                if let Ok(inner) = window.try_borrow()
                    && let Some(sheet) = &inner.sheet
                {
                    let _ = sheet.target.Resize(&size);
                }
                let _ = InvalidateRect(Some(handle), None, false);
                return LRESULT(0);
            }
            WM_CLOSE if inner.scene.page().is_busy() => return LRESULT(0),
            WM_DESTROY => {
                inner.sheet = None;
                PostQuitMessage(0);
                return LRESULT(0);
            }
            _ => {
                drop(inner);
                return usual();
            }
        };
        drop(inner);
        do_after(handle, after);
        LRESULT(0)
    }
}

fn place(handle: HWND, point: LPARAM) -> [f32; 2] {
    let scale = unsafe { GetDpiForWindow(handle) } as f32 / USUAL_DPI;
    let [x, y] = [point.0 as i16, (point.0 >> 16) as i16];
    [f32::from(x) / scale, f32::from(y) / scale]
}

unsafe fn do_after(handle: HWND, after: After) {
    unsafe {
        match after {
            After::Nothing => {}
            After::Tell(title) => drop(SetWindowTextW(handle, &HSTRING::from(title))),
            After::Hide => drop(ShowWindow(handle, SW_MINIMIZE)),
            After::Close => return drop(DestroyWindow(handle)),
        }
        let _ = InvalidateRect(Some(handle), None, false);
    }
}
