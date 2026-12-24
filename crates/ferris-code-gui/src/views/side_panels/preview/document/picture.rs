use std::path::Path;

use eframe::egui::{Rect, Sense, Ui, Vec2, vec2};

use common::FileView;

use crate::ui::images::pictures::{self, Detail};
use crate::views::side_panels::preview::document::zoom::Zoom;

const AROUND: f32 = 14.0;
const ROUNDING: u8 = 6;

pub(super) fn picture(ui: &mut Ui, file: &FileView) {
    let path = Path::new(&file.place);
    let size = pictures::size_of(ui.ctx(), path, Detail::Full);
    let (id, zoom, area) = Zoom::of(ui, &file.path).parts();
    let room = ui.available_size();
    let shown = area.show(ui, |ui| {
        let most = (room - Vec2::splat(2.0 * AROUND)).max(Vec2::splat(40.0));
        let whole = fitted(size.unwrap_or(most), most, ui.ctx().pixels_per_point()) * zoom;
        let around = (whole + Vec2::splat(2.0 * AROUND)).max(vec2(room.x, 0.0));
        let (area, _) = ui.allocate_exact_size(around, Sense::hover());
        let place = Rect::from_center_size(area.center(), whole);
        let p = ui.painter();
        pictures::paint(p, place, Some(path), Detail::Full, ROUNDING);
    });
    Zoom::keep(ui, id, zoom, &shown);
}

fn fitted(pixels: Vec2, most: Vec2, scale: f32) -> Vec2 {
    let natural = pixels / scale;
    natural * (most / natural).min_elem().min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fits_and_never_grows_by_itself() {
        let most = vec2(400.0, 300.0);
        assert_eq!(fitted(vec2(1500.0, 750.0), most, 1.5), vec2(400.0, 200.0));
        assert_eq!(fitted(vec2(150.0, 60.0), most, 1.5), vec2(100.0, 40.0));
    }
}
