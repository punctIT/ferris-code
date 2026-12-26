use std::cell::RefCell;
use std::mem::size_of;
use std::ptr::from_ref;
use std::time::Instant;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1CreateFactory,
    ID2D1Factory, ID2D1HwndRenderTarget,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    ScreenToClient, ValidateRect,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN,
    VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, HTCAPTION, HTCLIENT,
    IDC_ARROW, IDC_HAND, IsIconic, LoadCursorW, LoadIconW, MSG, PostQuitMessage, RegisterClassW,
    SPI_GETCLIENTAREAANIMATION, SW_MINIMIZE, SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOZORDER, SetCursor, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    SetWindowTextW, ShowWindow, SystemParametersInfoW, TranslateMessage, WINDOW_EX_STYLE, WM_CLOSE,
    WM_CREATE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_SETCURSOR, WM_TIMER, WNDCLASSW,
    WS_CAPTION, WS_MINIMIZEBOX, WS_SYSMENU,
};
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, Result, w};

use crate::windows::setup::steps::flow::Next;
use crate::windows::setup::steps::pages::{Page, Press};
use crate::windows::setup::window::art::Art;
use crate::windows::setup::window::canvas::{Canvas, Fonts};
use crate::windows::setup::window::scene::{Scene, Spot};
use crate::windows::setup::window::shapes::{HEIGHT, WIDTH};

const CLASS: PCWSTR = w!("ferris-code-setup");
const ICON: PCWSTR = PCWSTR(1 as _);
const TIMER: usize = 1;
const FRAME: u32 = 33;
const USUAL_DPI: f32 = 96.0;

type Answer<'a> = &'a mut dyn FnMut(Option<Press>) -> Next;

enum After {
    Nothing,
    Tell(String),
    Hide,
    Close,
}

struct Sheet {
    target: ID2D1HwndRenderTarget,
    canvas: Canvas,
}

struct Window<'a> {
    factory: ID2D1Factory,
    fonts: Fonts,
    sheet: Option<Sheet>,
    scene: Scene,
    started: Instant,
    is_still: bool,
    is_tracked: bool,
    answer: Answer<'a>,
}

pub fn show(first: Page, answer: Answer<'_>) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let fonts = Fonts::new()?;
        let title = first.title.clone();
        let window = RefCell::new(Window {
            factory: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
            scene: Scene::new(&fonts, first)?,
            fonts,
            sheet: None,
            started: Instant::now(),
            is_still: !moves(),
            is_tracked: false,
            answer,
        });
        open(&window, &title)?;
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

unsafe fn open(window: &RefCell<Window<'_>>, title: &str) -> Result<()> {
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

fn moves() -> bool {
    let mut moves = BOOL::from(true);
    let answer = Some((&raw mut moves).cast());
    let known =
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, answer, Default::default()) };
    known.is_err() || moves.as_bool()
}

impl Window<'_> {
    fn now(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    fn paint(&mut self, handle: HWND) -> Result<()> {
        if self.sheet.is_none() {
            let how = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd: handle,
                pixelSize: scaled(handle),
                ..Default::default()
            };
            let target = unsafe {
                self.factory
                    .CreateHwndRenderTarget(&Default::default(), &how)?
            };
            let canvas = Canvas::new(target.cast()?, &Art::read()?)?;
            self.sheet = Some(Sheet { target, canvas });
        }
        let Some(sheet) = &self.sheet else {
            return Ok(());
        };
        let dpi = unsafe { GetDpiForWindow(handle) } as f32;
        unsafe { sheet.target.SetDpi(dpi, dpi) };
        let (now, is_still) = (self.now(), self.is_still);
        let mut drawn = Ok(());
        let ended = sheet
            .canvas
            .draw(|canvas| drawn = self.scene.draw(canvas, now, is_still));
        ended.and(drawn)
    }

    fn follow(&mut self, next: Next) -> After {
        match next {
            Next::Stay => After::Nothing,
            Next::Close => After::Close,
            Next::Go(page) => {
                let (title, now) = (page.title.clone(), self.now());
                match self.scene.change(&self.fonts, page, now) {
                    Ok(()) => After::Tell(title),
                    Err(_) => After::Close,
                }
            }
        }
    }

    fn take(&mut self, spot: Spot) -> After {
        match spot {
            Spot::Hide => After::Hide,
            Spot::Close => After::Close,
            Spot::Offer(place) => match self.scene.press(place) {
                Some(press) => {
                    let next = (self.answer)(Some(press));
                    self.follow(next)
                }
                None => After::Nothing,
            },
        }
    }

    fn key(&mut self, key: u16) -> After {
        let is_back = unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
        match key {
            key if key == VK_TAB.0 => self.scene.focus_next(is_back),
            key if [VK_RIGHT.0, VK_DOWN.0].contains(&key) => self.scene.focus_next(false),
            key if [VK_LEFT.0, VK_UP.0].contains(&key) => self.scene.focus_next(true),
            key if [VK_RETURN.0, VK_SPACE.0].contains(&key) => {
                return match self.scene.chosen() {
                    Some(place) => self.take(Spot::Offer(place)),
                    None => After::Nothing,
                };
            }
            key if key == VK_ESCAPE.0 && !self.scene.page().is_busy() => return After::Close,
            _ => {}
        }
        After::Nothing
    }
}

fn scaled(handle: HWND) -> D2D_SIZE_U {
    let scale = unsafe { GetDpiForWindow(handle) } as f32 / USUAL_DPI;
    D2D_SIZE_U {
        width: (WIDTH * scale).round() as u32,
        height: (HEIGHT * scale).round() as u32,
    }
}

fn place(handle: HWND, point: LPARAM) -> [f32; 2] {
    let scale = unsafe { GetDpiForWindow(handle) } as f32 / USUAL_DPI;
    let [x, y] = [point.0 as i16, (point.0 >> 16) as i16];
    [f32::from(x) / scale, f32::from(y) / scale]
}

unsafe extern "system" fn heard(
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
