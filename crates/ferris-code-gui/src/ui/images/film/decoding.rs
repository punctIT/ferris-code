use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::ColorImage;
use image::codecs::gif::GifDecoder;
use image::codecs::png::PngDecoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::{self, FilterType};
use image::{
    AnimationDecoder, DynamicImage, Frames, ImageDecoder, ImageFormat, ImageReader, ImageResult,
    Limits, RgbaImage,
};

use crate::ui::images::film::Kind;

pub(super) const KEPT_BYTES: usize = 16 * 1024 * 1024;
const TOO_FAST: Duration = Duration::from_millis(10);
const USUAL_DELAY: Duration = Duration::from_millis(100);
const LARGEST_SIDE: u32 = 8192;
const SOFT_SIDE: u32 = 72;
const SOFT_BLUR: f32 = 1.6;

type Source = BufReader<File>;

#[derive(Clone)]
pub(super) struct Picture {
    pub(super) image: Arc<ColorImage>,
    pub(super) soft: Option<Arc<ColorImage>>,
    pub(super) lasts: Option<Duration>,
}

impl Picture {
    pub(super) fn weight(&self) -> usize {
        self.image.pixels().len() * 4
    }
}

impl Kind {
    fn longest_side(self, moving: bool) -> u32 {
        match self {
            Self::Background { .. } if moving => 1280,
            Self::Background { .. } => 2048,
            Self::Mascot { .. } => 384,
            Self::Preview => 320,
        }
    }
}

pub(super) fn show_all(
    path: &Path,
    kind: Kind,
    mut show: impl FnMut(Picture) -> bool,
) -> ImageResult<()> {
    let Some(first) = frames(path)? else {
        show(prepared(still(path)?, kind, None));
        return Ok(());
    };
    let mut frames = Some(first);
    let mut weight = 0;
    loop {
        let round = match frames.take() {
            Some(frames) => Some(frames),
            None => self::frames(path)?,
        };
        let mut count = 0;
        for frame in round.into_iter().flatten() {
            let Ok(frame) = frame else {
                break;
            };
            let delay = Duration::from(frame.delay());
            let delay = if delay <= TOO_FAST {
                USUAL_DELAY
            } else {
                delay
            };
            let picture = prepared(frame.into_buffer(), kind, Some(delay));
            weight += picture.weight();
            count += 1;
            if !show(picture) {
                return Ok(());
            }
        }
        if count == 0 || weight <= KEPT_BYTES {
            return Ok(());
        }
    }
}

fn frames(path: &Path) -> ImageResult<Option<Frames<'static>>> {
    let format = ImageReader::open(path)?.with_guessed_format()?.format();
    let source = || File::open(path).map(BufReader::new);
    Ok(match format {
        Some(ImageFormat::Gif) => {
            let mut decoder = GifDecoder::new(source()?)?;
            decoder.set_limits(limits())?;
            Some(decoder.into_frames())
        }
        Some(ImageFormat::WebP) => {
            let mut decoder = WebPDecoder::<Source>::new(source()?)?;
            decoder.set_limits(limits())?;
            decoder.has_animation().then(|| decoder.into_frames())
        }
        Some(ImageFormat::Png) => {
            let decoder = PngDecoder::<Source>::with_limits(source()?, limits())?;
            match decoder.is_apng()? {
                true => Some(decoder.apng()?.into_frames()),
                false => None,
            }
        }
        _ => None,
    })
}

fn still(path: &Path) -> ImageResult<RgbaImage> {
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    reader.limits(limits());
    let mut decoder = reader.into_decoder()?;
    let turned = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(turned);
    Ok(image.into_rgba8())
}

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(LARGEST_SIDE);
    limits.max_image_height = Some(LARGEST_SIDE);
    limits
}

fn prepared(mut image: RgbaImage, kind: Kind, lasts: Option<Duration>) -> Picture {
    for pixel in image.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        if a < 255 {
            let part = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
            pixel.0 = [part(r), part(g), part(b), a];
        }
    }
    let most = kind.longest_side(lasts.is_some());
    let mut soft = None;
    match kind {
        Kind::Background { blur } => {
            let coarser = (blur / 2).max(1);
            image = shrunk(image, most / coarser);
            if blur > 0 {
                image = imageops::fast_blur(&image, blur as f32 / coarser as f32);
            }
            let small = imageops::thumbnail(&image, SOFT_SIDE, soft_height(&image));
            soft = Some(as_texture(&imageops::fast_blur(&small, SOFT_BLUR)));
        }
        Kind::Mascot { pixelated: true } if image.width().max(image.height()) > most => {
            let (width, height) = fitted(&image, most);
            image = imageops::resize(&image, width, height, FilterType::Nearest);
        }
        Kind::Mascot { .. } | Kind::Preview => image = shrunk(image, most),
    }
    Picture {
        image: as_texture(&image),
        soft,
        lasts,
    }
}

fn soft_height(image: &RgbaImage) -> u32 {
    let height = u64::from(SOFT_SIDE) * u64::from(image.height());
    (height / u64::from(image.width().max(1))).clamp(1, 512) as u32
}

fn fitted(image: &RgbaImage, most: u32) -> (u32, u32) {
    let longest = f64::from(image.width().max(image.height()));
    let side = |side: u32| {
        (f64::from(side) * f64::from(most) / longest)
            .round()
            .max(1.0)
    };
    (side(image.width()) as u32, side(image.height()) as u32)
}

fn shrunk(image: RgbaImage, most: u32) -> RgbaImage {
    if image.width().max(image.height()) <= most {
        return image;
    }
    let (width, height) = fitted(&image, most);
    imageops::thumbnail(&image, width, height)
}

fn as_texture(image: &RgbaImage) -> Arc<ColorImage> {
    let size = [image.width() as usize, image.height() as usize];
    let pixels = image.as_raw();
    Arc::new(ColorImage::from_rgba_premultiplied(size, pixels))
}
