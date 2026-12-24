use eframe::egui::{
    Align, CursorIcon, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::Picture;

use crate::state::Action;
use crate::ui::images::pictures::{self, Detail};
use crate::ui::theme::color;
use crate::views::ViewContext;

const GAP: f32 = 8.0;
const ROUNDING: u8 = 10;
const LEAST: f32 = 40.0;
const ALONE: Vec2 = vec2(340.0, 260.0);
const AMONG_OTHERS: Vec2 = vec2(220.0, 160.0);
const MADE: Vec2 = vec2(440.0, 440.0);

pub(in crate::views) fn show(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    shown: &[&Picture],
    side: Align,
) {
    let most = if shown.len() == 1 {
        ALONE
    } else {
        AMONG_OTHERS
    };
    show_within(ui, cx, shown, side, most);
}

pub(in crate::views) fn show_made(ui: &mut Ui, cx: &mut ViewContext<'_>, picture: &Picture) {
    show_within(ui, cx, &[picture], Align::Min, MADE);
}

fn show_within(ui: &mut Ui, cx: &mut ViewContext<'_>, shown: &[&Picture], side: Align, most: Vec2) {
    let width = ui.available_width();
    let places = places(shown, width, side, most);
    let bottom = places.iter().map(|place| place.bottom());
    let height = bottom.fold(0.0, f32::max);
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    for (index, (picture, place)) in shown.iter().zip(places).enumerate() {
        let rect = place.translate(area.min.to_vec2());
        let resp = ui.interact(rect, ui.scope_id().with(("picture", index)), Sense::click());
        resp.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, format!("Picture {}", picture.name))
        });
        let path = pictures::path_of(ui.ctx(), picture);
        pictures::paint(ui.painter(), rect, path.as_deref(), Detail::Small, ROUNDING);
        let line = if resp.hovered() {
            color::accent()
        } else {
            color::border()
        };
        let line = Stroke::new(1.0, line);
        (ui.painter()).rect_stroke(rect, ROUNDING, line, StrokeKind::Inside);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            cx.act(Action::ShowPicture((*picture).clone()));
        }
    }
}

fn places(shown: &[&Picture], width: f32, side: Align, most: Vec2) -> Vec<Rect> {
    let most = most.min(vec2(width, most.y));
    let mut rows: Vec<Vec<Vec2>> = vec![Vec::new()];
    let mut used = 0.0;
    for picture in shown {
        let size = fitted(picture, most);
        if used + size.x > width && used > 0.0 {
            rows.push(Vec::new());
            used = 0.0;
        }
        used += size.x + GAP;
        if let Some(row) = rows.last_mut() {
            row.push(size);
        }
    }
    let mut places = Vec::with_capacity(shown.len());
    let mut top = 0.0;
    for row in rows {
        let whole = row.iter().map(|size| size.x + GAP).sum::<f32>() - GAP;
        let mut left = if side == Align::Max {
            width - whole
        } else {
            0.0
        };
        let height = row.iter().map(|size| size.y).fold(0.0, f32::max);
        for size in row {
            places.push(Rect::from_min_size(pos2(left, top), size));
            left += size.x + GAP;
        }
        top += height + GAP;
    }
    places
}

pub(in crate::views) fn fitted(picture: &Picture, most: Vec2) -> Vec2 {
    let size = vec2(picture.width.max(1) as f32, picture.height.max(1) as f32);
    let scale = (most / size).min_elem().min(1.0);
    (size * scale).max(Vec2::splat(LEAST).min(most)).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, height: u32) -> Picture {
        Picture {
            file: String::new(),
            name: String::new(),
            width,
            height,
        }
    }

    #[test]
    fn a_picture_keeps_its_shape_and_never_grows() {
        assert_eq!(fitted(&picture(680, 200), ALONE), vec2(340.0, 100.0));
        assert_eq!(fitted(&picture(100, 80), ALONE), vec2(100.0, 80.0));
        assert_eq!(fitted(&picture(1500, 10), ALONE), vec2(340.0, LEAST));
    }

    #[test]
    fn pictures_go_on_the_next_row_when_there_is_no_room() {
        let wide = picture(440, 200);
        let shown = [&wide, &wide, &wide];
        let left = places(&shown, 500.0, Align::Min, AMONG_OTHERS);
        let corners: Vec<_> = left.iter().map(|place| place.min).collect();
        assert_eq!(
            corners,
            [pos2(0.0, 0.0), pos2(228.0, 0.0), pos2(0.0, 108.0)]
        );
        let right = places(&shown, 500.0, Align::Max, AMONG_OTHERS);
        assert_eq!(right[2].right(), 500.0);
        assert_eq!(right[1].right(), 500.0);
        let narrow = places(&[&wide], 100.0, Align::Min, ALONE);
        assert_eq!(narrow[0].width(), 100.0);
    }
}
