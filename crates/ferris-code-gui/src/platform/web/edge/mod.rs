mod engine;
mod events;
mod glimpse;
mod hand;
mod pane;
mod stage;

use std::path::PathBuf;
use std::rc::Rc;

use common::PageDeed;
use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;

use crate::platform::web::edge::engine::{Engine, Shared};
use crate::platform::web::edge::pane::Pane;
use crate::platform::web::{Content, Move, News, Place, Start};

pub struct Browser {
    shared: Rc<Shared>,
    place: Place,
    shown: bool,
    light: bool,
}

fn handle_of(window: &impl HasWindowHandle) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(window) => Some(HWND(window.hwnd.get() as *mut _)),
        _ => None,
    }
}

impl Browser {
    pub fn start(window: &impl HasWindowHandle, start: Start<'_>) -> Option<Self> {
        let pane = Pane::inside(handle_of(window)?).ok()?;
        pane.put(&start.place);
        let shared = Shared::new(
            pane,
            start.content,
            start.place.area,
            start.light,
            start.wake,
        );
        engine::start(&shared, start.folder).ok()?;
        Some(Self {
            shared,
            place: start.place,
            shown: false,
            light: start.light,
        })
    }

    pub fn news(&self) -> Vec<News> {
        self.shared.news.take()
    }

    pub fn open(&self, address: &str) {
        self.shared
            .content
            .replace(Content::Site(address.to_owned()));
        self.with(|engine| engine.open(address));
    }

    pub fn tell(&self, message: &str) {
        self.with(|engine| engine.tell(message));
    }

    pub fn make(&self, step: Move) {
        self.with(|engine| engine.make(step));
    }

    pub fn show(&mut self, place: Place) {
        if self.place != place {
            self.shared.pane.put(&place);
            if self.place.area != place.area {
                self.with(|engine| engine.fill(place.area));
            }
            self.shared.area.set(place.area);
            self.place = place;
        }
        if !self.shown && self.shared.has_content.get() {
            self.shown = true;
            self.with(Engine::wake);
            self.shared.pane.show();
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            self.shown = false;
            self.shared.pane.hide();
            self.with(Engine::look_away);
        }
    }

    pub fn look_away(&self) {
        if !self.shown {
            self.with(Engine::look_away);
        }
    }

    pub fn act(&self, deed: PageDeed) {
        self.with(|engine| {
            if !self.shown {
                engine.wake()?;
            }
            engine.act(&self.shared, deed)
        });
    }

    pub fn look(&self, most_bytes: u32, picture: Option<PathBuf>) {
        self.with(|engine| {
            if !self.shown {
                engine.wake()?;
            }
            engine.look(&self.shared, most_bytes, picture)
        });
    }

    pub fn do_without_picture(&self) {
        self.shared.tell_glimpse();
    }

    pub fn save_memory(&self) {
        self.with(Engine::save_memory);
    }

    pub fn stand_still(&self) {
        self.with(Engine::stand_still);
    }

    pub fn is_heard(&self) -> bool {
        let engine = self.shared.engine.borrow();
        engine.as_ref().is_some_and(Engine::is_heard)
    }

    pub fn follow_theme(&mut self, light: bool) {
        if self.light != light {
            self.light = light;
            self.shared.light.set(light);
            self.with(|engine| engine.follow_theme(light));
        }
    }

    pub fn window_moved(&self) {
        self.with(Engine::window_moved);
    }

    pub fn has_focus(&self) -> bool {
        self.shared.has_focus.get() && self.shared.pane.is_in_front()
    }

    pub fn give_focus_back(&self) {
        self.shared.pane.give_focus_back();
    }

    fn with(&self, act: impl FnOnce(&Engine) -> windows::core::Result<()>) {
        if let Some(engine) = self.shared.engine.borrow().as_ref()
            && let Err(err) = act(engine)
        {
            eprintln!("ferris-code: the browser refused: {err}");
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.shared.pane.hide();
        if let Some(engine) = self.shared.engine.take() {
            engine.close();
        }
        self.shared.pane.remove();
    }
}
