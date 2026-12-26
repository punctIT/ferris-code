use eframe::egui::Color32;

use crate::ui::theme::colors::palette::mixed;

pub const READABLE: f32 = 4.5;
const STEPS: u8 = 20;

fn luminance(color: Color32) -> f32 {
    let linear = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn is_dark(color: Color32) -> bool {
    contrast(color, Color32::WHITE) > contrast(color, Color32::BLACK)
}

pub fn readable(ink: Color32, on: &[Color32]) -> Color32 {
    let worst = |ink: Color32| {
        let each = on.iter().map(|back| contrast(ink, *back));
        each.fold(f32::INFINITY, f32::min)
    };
    let end = match on.first() {
        Some(back) if is_dark(*back) => Color32::WHITE,
        _ => Color32::BLACK,
    };
    let steps = (0..=STEPS).map(|step| mixed(ink, end, f32::from(step) / f32::from(STEPS)));
    let mut steps = steps.skip_while(|ink| worst(*ink) < READABLE);
    steps.next().unwrap_or(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::hex;

    #[test]
    fn a_pale_ink_is_made_stronger_only_as_much_as_needed() {
        let paper = hex(0xFFFFFF);
        let ink = readable(hex(0xAAAAAA), &[paper]);
        assert!(contrast(ink, paper) >= READABLE);
        assert!(contrast(ink, paper) < READABLE + 1.0);
        let fine = hex(0x333333);
        assert_eq!(readable(fine, &[paper]), fine);
        let night = hex(0x101418);
        assert!(contrast(readable(hex(0x223344), &[night]), night) >= READABLE);
    }
}
