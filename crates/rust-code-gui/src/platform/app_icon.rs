use eframe::egui::IconData;
use image::{RgbaImage, imageops};

const MASCOT_PNG: &[u8] = include_bytes!("../../../../assets/mascot/mascot.png");

pub fn ferris(size: u32) -> Option<IconData> {
    let decoded = image::load_from_memory(MASCOT_PNG).ok()?.to_rgba8();
    let (w, h) = decoded.dimensions();
    let side = w.max(h);
    let mut square = RgbaImage::new(side, side);
    imageops::overlay(
        &mut square,
        &decoded,
        i64::from((side - w) / 2),
        i64::from((side - h) / 2),
    );
    let icon = imageops::resize(&square, size, size, imageops::FilterType::Lanczos3);
    Some(IconData {
        rgba: icon.into_raw(),
        width: size,
        height: size,
    })
}

#[cfg(test)]
mod tests {
    use super::ferris;

    #[test]
    fn makes_square_icons() {
        let icon = ferris(32).expect("the mascot png decodes");
        assert_eq!((icon.width, icon.height), (32, 32));
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);
        assert!(icon.rgba.chunks(4).any(|px| px[3] > 200));
    }
}
