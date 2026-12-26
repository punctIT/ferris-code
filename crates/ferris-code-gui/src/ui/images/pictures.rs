use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::{Picture, data};
use eframe::egui::epaint::RectShape;
use eframe::egui::{
    Color32, ColorImage, Context, Id, Painter, Rect, TextureHandle, TextureOptions, Vec2,
    ViewportId, pos2,
};
use image::{DynamicImage, ImageDecoder, ImageReader, ImageResult};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::color;

const LOADED_AT_ONCE: usize = 2;
const KEPT_UNSEEN: f64 = 10.0;
const WHOLE: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Detail {
    Small,
    Full,
}

impl Detail {
    fn longest_side(self) -> u32 {
        match self {
            Self::Small => 640,
            Self::Full => 1568,
        }
    }
}

#[derive(Clone)]
enum Look {
    Loading,
    Ready(TextureHandle),
    Missing,
}

struct Slot {
    look: Look,
    seen: f64,
}

#[derive(Default)]
struct Gallery {
    folder: Option<PathBuf>,
    slots: HashMap<(PathBuf, Detail), Slot>,
}

type Shared = Arc<Mutex<Gallery>>;

fn shared(ctx: &Context) -> Shared {
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Shared>(Id::unique("pictures"))
            .clone()
    })
}

fn lock(gallery: &Shared) -> MutexGuard<'_, Gallery> {
    gallery.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn install(ctx: &Context, data: Option<PathBuf>) {
    lock(&shared(ctx)).folder = data.map(|data| data::pictures_in(&data));
}

pub fn path_of(ctx: &Context, picture: &Picture) -> Option<PathBuf> {
    let gallery = shared(ctx);
    let gallery = lock(&gallery);
    Some(gallery.folder.as_ref()?.join(&picture.file))
}

pub fn tidy(ctx: &Context) {
    let now = ctx.input(|input| input.time);
    let gallery = shared(ctx);
    let mut gallery = lock(&gallery);
    if !gallery.slots.is_empty() {
        gallery
            .slots
            .retain(|_, slot| matches!(slot.look, Look::Loading) || now - slot.seen < KEPT_UNSEEN);
    }
}

pub fn paint(p: &Painter, rect: Rect, path: Option<&Path>, detail: Detail, rounding: u8) {
    if !p.clip_rect().intersects(rect) {
        return;
    }
    match path.map_or(Look::Missing, |path| look(p.ctx(), path, detail)) {
        Look::Ready(texture) => {
            let part = middle_of(texture.resolution_vec2(), rect.size());
            let shape = RectShape::filled(rect, rounding, Color32::WHITE);
            p.add(shape.with_texture(texture.id(), part));
        }
        Look::Loading => {
            p.rect_filled(rect, rounding, color::selected());
        }
        Look::Missing => {
            p.rect_filled(rect, rounding, color::selected());
            let side = rect.size().min_elem().min(48.0) * 0.5;
            let place = Rect::from_center_size(rect.center(), Vec2::splat(side));
            icons::paint(p, place, Icon::Image, color::muted());
        }
    }
}

pub fn size_of(ctx: &Context, path: &Path, detail: Detail) -> Option<Vec2> {
    match look(ctx, path, detail) {
        Look::Ready(texture) => Some(texture.resolution_vec2()),
        Look::Loading | Look::Missing => None,
    }
}

pub fn forget(ctx: &Context, path: &Path) {
    let gallery = shared(ctx);
    lock(&gallery).slots.retain(|(known, _), _| known != path);
}

pub fn middle_of(texture: Vec2, shown: Vec2) -> Rect {
    let wider = (texture.x * shown.y) / (texture.y * shown.x);
    if !wider.is_finite() {
        return WHOLE;
    }
    let part = Vec2::new((1.0 / wider).min(1.0), wider.min(1.0));
    Rect::from_center_size(pos2(0.5, 0.5), part)
}

fn look(ctx: &Context, path: &Path, detail: Detail) -> Look {
    let now = ctx.input(|input| input.time);
    let shared = shared(ctx);
    let mut gallery = lock(&shared);
    let key = (path.to_owned(), detail);
    if let Some(slot) = gallery.slots.get_mut(&key) {
        slot.seen = now;
        return slot.look.clone();
    }
    let slots = gallery.slots.values();
    let loading = slots.filter(|slot| matches!(slot.look, Look::Loading));
    if loading.count() >= LOADED_AT_ONCE {
        return Look::Loading;
    }
    let look = Look::Loading;
    gallery.slots.insert(key.clone(), Slot { look, seen: now });
    let (ctx, shared) = (ctx.clone(), shared.clone());
    std::thread::spawn(move || {
        let look = match read(&key.0, detail) {
            Ok(image) => {
                let name = key.0.to_string_lossy();
                Look::Ready(ctx.load_texture(name, image, TextureOptions::LINEAR))
            }
            Err(_) => Look::Missing,
        };
        if let Some(slot) = lock(&shared).slots.get_mut(&key) {
            slot.look = look;
        }
        ctx.request_repaint_of(ViewportId::ROOT);
    });
    Look::Loading
}

fn read(path: &Path, detail: Detail) -> ImageResult<ColorImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut decoder = reader.into_decoder()?;
    let turned = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(turned);
    let most = detail.longest_side();
    if image.width().max(image.height()) > most {
        image = image.thumbnail(most, most);
    }
    let image = image.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

#[cfg(test)]
mod tests {
    use eframe::egui::vec2;

    use super::*;

    #[test]
    fn only_the_middle_is_shown_when_the_shape_differs() {
        let part = middle_of(vec2(200.0, 100.0), vec2(50.0, 50.0));
        assert_eq!(part, Rect::from_x_y_ranges(0.25..=0.75, 0.0..=1.0));
        let part = middle_of(vec2(100.0, 200.0), vec2(50.0, 50.0));
        assert_eq!(part, Rect::from_x_y_ranges(0.0..=1.0, 0.25..=0.75));
        assert_eq!(middle_of(vec2(80.0, 60.0), vec2(40.0, 30.0)), WHOLE);
        assert_eq!(middle_of(Vec2::ZERO, Vec2::ZERO), WHOLE);
    }

    #[test]
    fn big_pictures_are_made_small() {
        let name = format!("ferris-code-look-{}.png", std::process::id());
        let path = std::env::temp_dir().join(name);
        DynamicImage::new_rgb8(2000, 1000).save(&path).unwrap();
        assert_eq!(read(&path, Detail::Small).unwrap().resolution(), [640, 320]);
        assert_eq!(read(&path, Detail::Full).unwrap().resolution(), [1568, 784]);
        std::fs::write(&path, "words").unwrap();
        assert!(read(&path, Detail::Small).is_err());
        std::fs::remove_file(&path).unwrap();
    }
}
