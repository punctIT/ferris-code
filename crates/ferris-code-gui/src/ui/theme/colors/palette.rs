use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};

use eframe::egui::Color32;

use crate::ui::theme::usual;

static LIGHTNESS: AtomicU32 = AtomicU32::new(0);
static CHOSEN: Mutex<Option<Palette>> = Mutex::new(None);
static CHOSEN_ID: AtomicU64 = AtomicU64::new(0);

pub fn lightness() -> f32 {
    f32::from_bits(LIGHTNESS.load(Ordering::Relaxed))
}

pub fn is_light() -> bool {
    lightness() >= 0.5
}

pub fn blend(dark: Color32, light: Color32) -> Color32 {
    mixed(dark, light, lightness())
}

pub fn mixed(from: Color32, to: Color32, t: f32) -> Color32 {
    match t {
        t if t <= 0.0 => from,
        t if t >= 1.0 => to,
        t => from.lerp_to_gamma(to, t),
    }
}

pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub fn chosen_id() -> u64 {
    CHOSEN_ID.load(Ordering::Relaxed)
}

pub fn chosen() -> Palette {
    let chosen = CHOSEN.lock().unwrap_or_else(PoisonError::into_inner);
    chosen.unwrap_or(*usual(false))
}

pub(in crate::ui::theme) fn choose(palette: &Palette) {
    let mut hasher = DefaultHasher::new();
    palette.hash(&mut hasher);
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(*palette);
    CHOSEN_ID.store(hasher.finish(), Ordering::Relaxed);
}

pub(in crate::ui::theme) fn show(palette: &Palette, lightness: f32) {
    LIGHTNESS.store(lightness.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    SHOWN.set(palette);
}

pub(in crate::ui::theme) fn shown() -> Palette {
    SHOWN.get()
}

fn load(from: &AtomicU32) -> Color32 {
    let [r, g, b, _] = from.load(Ordering::Relaxed).to_le_bytes();
    Color32::from_rgb(r, g, b)
}

fn store(to: &AtomicU32, color: Color32) {
    to.store(u32::from_le_bytes(color.to_array()), Ordering::Relaxed);
}

macro_rules! palette {
    ($($name:ident)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct Palette {
            $(pub $name: Color32,)*
        }

        impl Palette {
            pub const NAMES: &[&str] = &[$(stringify!($name),)*];

            pub fn get_mut(&mut self, name: &str) -> Option<&mut Color32> {
                match name {
                    $(stringify!($name) => Some(&mut self.$name),)*
                    _ => None,
                }
            }

            pub fn mixed(&self, other: &Self, t: f32) -> Self {
                Self { $($name: mixed(self.$name, other.$name, t),)* }
            }

            pub fn of(color: Color32) -> Self {
                Self { $($name: color,)* }
            }
        }

        struct Shown {
            $($name: AtomicU32,)*
        }

        impl Shown {
            fn set(&self, palette: &Palette) {
                $(store(&self.$name, palette.$name);)*
            }

            fn get(&self) -> Palette {
                Palette { $($name: load(&self.$name),)* }
            }
        }

        static SHOWN: LazyLock<Shown> = LazyLock::new(|| {
            let shown = Shown { $($name: AtomicU32::new(0),)* };
            shown.set(usual(false));
            shown
        });

        #[allow(dead_code)]
        pub mod color {
            use eframe::egui::Color32;

            use super::{SHOWN, load};

            $(pub fn $name() -> Color32 {
                load(&SHOWN.$name)
            })*
        }
    };
}

palette! {
    bg text accent

    sidebar code_bg preview_bg tasks_bg surface selected segment_on
    divider border input_border

    strong text_row secondary note muted disabled code_text

    accent_text accent_hover on_accent inline_code ferris

    green green_badge diff_add_bg diff_add_text diff_add_gutter
    red diff_del_bg diff_del_text diff_del_gutter
    blue yellow number function
}
