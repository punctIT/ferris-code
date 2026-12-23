use eframe::egui::IconData;
use image::imageops::{self, FilterType};

const PNG: &[u8] = include_bytes!("../../../../../assets/icon/icon-small.png");

pub fn of_size(size: u32) -> Option<IconData> {
    let drawn = image::load_from_memory(PNG).ok()?.to_rgba8();
    let icon = imageops::resize(&drawn, size, size, FilterType::Lanczos3);
    Some(IconData {
        rgba: icon.into_raw(),
        width: size,
        height: size,
    })
}

#[cfg(test)]
mod tests {
    use super::of_size;

    #[test]
    fn makes_square_icons() {
        let icon = of_size(32).expect("the icon decodes");
        assert_eq!((icon.width, icon.height), (32, 32));
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);
        assert!(icon.rgba.chunks(4).any(|px| px[3] > 200));
    }
}
