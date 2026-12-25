mod bubble;
mod pet;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use eframe::egui::{Context, Pos2, ViewportBuilder, ViewportClass, ViewportId};

use crate::mascot::desktop_pet::pet::{Pet, stage_in_window, window_size};
use crate::platform::screen;
use crate::state::SharedNotices;

pub(super) const TITLE: &str = "Ferris";

pub struct DesktopFerris {
    pet: Arc<Mutex<Pet>>,
    spawned_at: Option<Pos2>,
}

fn lock(pet: &Mutex<Pet>) -> MutexGuard<'_, Pet> {
    pet.lock().unwrap_or_else(PoisonError::into_inner)
}

fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("ferris-code-desktop-ferris")
}

impl DesktopFerris {
    pub fn new(notices: SharedNotices) -> Self {
        Self {
            pet: Arc::new(Mutex::new(Pet::new(notices))),
            spawned_at: None,
        }
    }

    pub fn show(&mut self, ctx: &Context, naps: bool, still: bool) {
        let ppp = ctx.pixels_per_point();
        let start = {
            let mut pet = lock(&self.pet);
            pet.naps = naps;
            pet.still = still;
            if !pet.placed {
                pet.enter(ctx, ppp);
            }
            *self
                .spawned_at
                .get_or_insert(pet.pos / ppp - stage_in_window())
        };
        let pet = self.pet.clone();
        ctx.show_viewport_deferred(viewport_id(), builder(start), move |ui, class| {
            if class != ViewportClass::EmbeddedWindow {
                lock(&pet).frame(ui);
            }
        });
    }

    pub fn hide(&mut self) {
        if self.spawned_at.take().is_some() {
            lock(&self.pet).leave();
        }
    }

    pub fn is_shown(&self) -> bool {
        self.spawned_at.is_some()
    }

    pub fn take_open_request(&self) -> bool {
        std::mem::take(&mut lock(&self.pet).open)
    }
}

fn builder(start: Pos2) -> ViewportBuilder {
    let window = ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size(window_size())
        .with_position(start)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false);
    screen::floating(window)
}
