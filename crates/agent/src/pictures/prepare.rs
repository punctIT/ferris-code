use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgb, RgbImage};

const LONGEST_SIDE: u32 = 1568;
const LONGEST_DECODED: u32 = 20_000;
const MOST_MEMORY: u64 = 400 * 1024 * 1024;
const MOST_BYTES: usize = 1_200_000;
const QUALITY: u8 = 85;

const NOT_A_PICTURE: &str = "it isn't a picture that can be opened";
const TOO_BIG: &str = "it is too big";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub bytes: Vec<u8>,
    pub ending: &'static str,
    pub width: u32,
    pub height: u32,
}

struct Opened {
    picture: DynamicImage,
    format: ImageFormat,
    is_turned: bool,
}

pub fn prepare(bytes: &[u8]) -> Result<Prepared, &'static str> {
    open(bytes)?.prepared(bytes)
}

pub fn prepare_whole(bytes: &[u8]) -> Result<(Prepared, Option<Prepared>), &'static str> {
    let opened = open(bytes)?;
    let whole = opened.as_it_is(bytes);
    let small = opened.prepared(bytes)?;
    Ok(match whole {
        Some(whole) if whole.bytes != small.bytes => (whole, Some(small)),
        _ => (small, None),
    })
}

fn open(bytes: &[u8]) -> Result<Opened, &'static str> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
    let mut reader = reader.map_err(|_| NOT_A_PICTURE)?;
    let format = reader.format().ok_or(NOT_A_PICTURE)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(LONGEST_DECODED);
    limits.max_image_height = Some(LONGEST_DECODED);
    limits.max_alloc = Some(MOST_MEMORY);
    reader.limits(limits);
    let explain = |err: image::ImageError| match err {
        image::ImageError::Limits(_) => TOO_BIG,
        _ => NOT_A_PICTURE,
    };
    let mut decoder = reader.into_decoder().map_err(explain)?;
    let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(explain)?;
    picture.apply_orientation(turned);
    Ok(Opened {
        picture,
        format,
        is_turned: turned != Orientation::NoTransforms,
    })
}

impl Opened {
    fn fits(&self) -> bool {
        self.picture.width().max(self.picture.height()) <= LONGEST_SIDE
    }

    fn as_it_is(&self, bytes: &[u8]) -> Option<Prepared> {
        let ending = match self.format {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            _ => return None,
        };
        (!self.is_turned).then(|| Prepared {
            bytes: bytes.to_vec(),
            ending,
            width: self.picture.width(),
            height: self.picture.height(),
        })
    }

    fn prepared(mut self, bytes: &[u8]) -> Result<Prepared, &'static str> {
        let is_small = self.fits() && bytes.len() <= MOST_BYTES;
        if let Some(whole) = self.as_it_is(bytes).filter(|_| is_small) {
            return Ok(whole);
        }
        if !self.fits() {
            let side = LONGEST_SIDE;
            self.picture = self.picture.resize(side, side, FilterType::CatmullRom);
        }
        write(&self.picture, self.format == ImageFormat::Jpeg).ok_or(NOT_A_PICTURE)
    }
}

fn write(picture: &DynamicImage, is_photo: bool) -> Option<Prepared> {
    let (width, height) = (picture.width(), picture.height());
    let done = |bytes, ending| Prepared {
        bytes,
        ending,
        width,
        height,
    };
    if !is_photo {
        let mut bytes = Vec::new();
        let flat = if picture.color().has_alpha() {
            DynamicImage::ImageRgba8(picture.to_rgba8())
        } else {
            DynamicImage::ImageRgb8(picture.to_rgb8())
        };
        flat.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .ok()?;
        if bytes.len() <= MOST_BYTES {
            return Some(done(bytes, "png"));
        }
    }
    let mut bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut bytes, QUALITY);
    on_white(picture).write_with_encoder(encoder).ok()?;
    Some(done(bytes, "jpg"))
}

fn on_white(picture: &DynamicImage) -> RgbImage {
    if !picture.color().has_alpha() {
        return picture.to_rgb8();
    }
    let see_through = picture.to_rgba8();
    RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [r, g, b, a] = see_through.get_pixel(x, y).0;
        let over = |c: u8| ((u32::from(c) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8;
        Rgb([over(r), over(g), over(b)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn encoded(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut out = Cursor::new(&mut bytes);
        picture.write_to(&mut out, format).unwrap();
        bytes
    }

    fn plain(width: u32, height: u32) -> DynamicImage {
        RgbImage::from_pixel(width, height, Rgb([200, 90, 40])).into()
    }

    #[test]
    fn a_small_picture_is_kept_as_it_is() {
        for (format, ending) in [(ImageFormat::Png, "png"), (ImageFormat::Jpeg, "jpg")] {
            let bytes = encoded(&plain(40, 20), format);
            let kept = prepare(&bytes).unwrap();
            assert_eq!((kept.ending, kept.width, kept.height), (ending, 40, 20));
            assert_eq!(kept.bytes, bytes);
        }
    }

    #[test]
    fn a_big_picture_gets_smaller_and_keeps_its_shape() {
        let kept = prepare(&encoded(&plain(4000, 1000), ImageFormat::Png)).unwrap();
        assert_eq!((kept.width, kept.height), (1568, 392));
        let again = image::load_from_memory(&kept.bytes).unwrap();
        assert_eq!((again.width(), again.height()), (1568, 392));
    }

    #[test]
    fn a_made_picture_keeps_its_size_next_to_a_small_one() {
        let bytes = encoded(&plain(2000, 1000), ImageFormat::Png);
        let (whole, small) = prepare_whole(&bytes).unwrap();
        assert_eq!((whole.width, whole.bytes == bytes), (2000, true));
        assert_eq!(small.map(|small| small.width), Some(1568));
        let bytes = encoded(&plain(200, 100), ImageFormat::Png);
        assert_eq!(prepare_whole(&bytes).unwrap().1, None);
        let other = encoded(&plain(200, 100), ImageFormat::WebP);
        assert_eq!(prepare_whole(&other).unwrap().0.ending, "png");
    }

    #[test]
    fn other_kinds_become_ones_that_every_model_knows() {
        for format in [ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
            let kept = prepare(&encoded(&plain(30, 30), format)).unwrap();
            assert_eq!(kept.ending, "png", "{format:?}");
        }
    }

    #[test]
    fn what_can_be_seen_through_becomes_white() {
        let glass = RgbaImage::from_fn(2, 1, |x, _| Rgba([0, 0, 0, if x == 0 { 0 } else { 255 }]));
        let flat = on_white(&glass.into());
        assert_eq!(flat.get_pixel(0, 0).0, [255; 3]);
        assert_eq!(flat.get_pixel(1, 0).0, [0; 3]);
    }

    #[test]
    fn something_else_is_not_a_picture() {
        assert_eq!(prepare(b"fn main() {}"), Err(NOT_A_PICTURE));
        let cut = &encoded(&plain(40, 40), ImageFormat::Png)[..60];
        assert_eq!(prepare(cut), Err(NOT_A_PICTURE));
    }
}
