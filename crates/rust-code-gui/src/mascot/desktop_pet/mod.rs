mod pet;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use eframe::egui::{Context, Pos2, ViewportBuilder, ViewportClass, ViewportId};

use crate::mascot::desktop_pet::pet::{Pet, window_size};

pub(super) const TITLE: &str = "Ferris";

pub struct DesktopFerris {
    pet: Arc<Mutex<Pet>>,
    spawned_at: Option<Pos2>,
}

fn lock(pet: &Mutex<Pet>) -> MutexGuard<'_, Pet> {
    pet.lock().unwrap_or_else(PoisonError::into_inner)
}

fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("rust-code-desktop-ferris")
}

impl Default for DesktopFerris {
    fn default() -> Self {
        Self {
            pet: Arc::new(Mutex::new(Pet::new())),
            spawned_at: None,
        }
    }
}

impl DesktopFerris {
    pub fn show(&mut self, ctx: &Context, naps: bool, still: bool) {
        let ppp = ctx.pixels_per_point();
        let start = {
            let mut pet = lock(&self.pet);
            pet.naps = naps;
            pet.still = still;
            if !pet.placed {
                pet.enter(ctx, ppp);
            }
            *self.spawned_at.get_or_insert(pet.pos / ppp)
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
    ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size(window_size())
        .with_position(start)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false)
        .with_mouse_passthrough(!cfg!(windows))
}
