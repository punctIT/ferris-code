mod events;
mod opening;

use std::cell::RefCell;
use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U;
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1CreateFactory,
    ID2D1Factory, ID2D1HwndRenderTarget,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB,
    VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage,
};
use windows::core::{Interface, Result};

use crate::windows::setup::steps::flow::Next;
use crate::windows::setup::steps::pages::{Page, Press};
use crate::windows::setup::window::art::Art;
use crate::windows::setup::window::canvas::{Canvas, Fonts};
use crate::windows::setup::window::frame::opening::{moves, open};
use crate::windows::setup::window::scene::{Scene, Spot};
use crate::windows::setup::window::shapes::{HEIGHT, WIDTH};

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
