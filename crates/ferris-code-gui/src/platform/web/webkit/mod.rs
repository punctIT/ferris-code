mod graphics;
#[allow(unsafe_code)]
pub mod helper;
mod orders;
mod wire;

use std::path::PathBuf;

use common::PageDeed;
use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};

use crate::platform::web::webkit::orders::{Beginning, Filling, Order};
use crate::platform::web::webkit::wire::Wire;
use crate::platform::web::{Content, Move, News, Place, Start};

pub use orders::ROLE;

pub struct Browser {
    wire: Wire,
    place: Place,
    shown: bool,
    light: bool,
}

fn number_of(window: &impl HasWindowHandle) -> Option<u32> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(window) => u32::try_from(window.window).ok(),
        RawWindowHandle::Xcb(window) => Some(window.window.get()),
        _ => None,
    }
}

impl Browser {
    pub fn start(window: &impl HasWindowHandle, start: Start<'_>) -> Option<Self> {
        let beginning = Beginning {
            window: number_of(window)?,
            filling: match start.content {
                Content::Site(address) => Filling::Site(address),
                Content::Stage(html) => Filling::Stage(html.to_owned()),
            },
            folder: start.folder.to_owned(),
            place: start.place.clone(),
            light: start.light,
        };
        Some(Self {
            wire: Wire::open(beginning, start.wake).ok()?,
            place: start.place,
            shown: false,
            light: start.light,
        })
    }

    pub fn news(&self) -> Vec<News> {
        self.wire.news()
    }

    pub fn open(&self, address: &str) {
        self.wire.send(Order::Open(address.to_owned()));
    }

    pub fn tell(&self, message: &str) {
        self.wire.send(Order::Tell(message.to_owned()));
    }

    pub fn make(&self, step: Move) {
        self.wire.send(Order::Make(step));
    }

    pub fn show(&mut self, place: Place) {
        if self.place != place {
            self.wire.send(Order::Stand(place.clone()));
            self.place = place;
        }
        if !self.shown && self.wire.has_content() {
            self.shown = true;
            self.wire.send(Order::Show);
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            self.shown = false;
            self.wire.send(Order::Hide);
        }
    }

    pub fn look_away(&self) {
        if !self.shown {
            self.wire.send(Order::Hide);
        }
    }

    pub fn act(&self, deed: PageDeed) {
        self.wire.send(Order::Act(deed));
    }

    pub fn look(&self, most_bytes: u32, picture: Option<PathBuf>) {
        self.wire.send(Order::Look {
            most_bytes,
            picture,
        });
    }

    pub fn do_without_picture(&self) {
        self.wire.send(Order::DoWithoutPicture);
    }

    pub fn save_memory(&self) {
        self.wire.send(Order::SaveMemory);
    }

    pub fn stand_still(&self) {
        self.wire.send(Order::StandStill);
    }

    pub fn is_heard(&self) -> bool {
        self.wire.is_heard()
    }

    pub fn follow_theme(&mut self, light: bool) {
        if self.light != light {
            self.light = light;
            self.wire.send(Order::FollowTheme { light });
        }
    }

    pub fn window_moved(&self) {}

    pub fn has_focus(&self) -> bool {
        self.wire.has_focus()
    }

    pub fn give_focus_back(&self) {
        self.wire.send(Order::GiveFocusBack);
    }
}
