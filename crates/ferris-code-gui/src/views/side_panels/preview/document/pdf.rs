use eframe::egui::{Color32, Context, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::path::Path;

use common::FileView;

use crate::platform::pdf::Trouble;
use crate::ui::images::pdf::{self, Pages, Wish};
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::side_panels::preview::document::zoom::Zoom;
use crate::views::side_panels::preview::{loading, note};

const AROUND: f32 = 14.0;
const BETWEEN: f32 = 12.0;
const WIDEST: f32 = 2600.0;
const TALLEST: f32 = 8000.0;

fn trouble(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::NoEngine => "PDF files can't be shown here. Open it in its own program.",
        Trouble::HasPassword => "This PDF has a password. Open it in its own program.",
        Trouble::CantRead => "This PDF can't be read.",
    }
}

fn place_of_the_page(file: &FileView) -> Id {
    Id::unique(("pdf-page", &file.path))
}

pub(super) fn pages_seen(ctx: &Context, file: &FileView) -> Option<String> {
    let seen = ctx.data(|data| data.get_temp::<(usize, usize)>(place_of_the_page(file)));
    seen.map(|(page, count)| format!("{page} / {count}"))
}

pub(super) fn pdf(ui: &mut Ui, cx: &ViewContext<'_>, file: &FileView) {
    let pages = pdf::open(ui.ctx(), Path::new(&file.place), file.version);
    match pages.sizes() {
        None => loading(ui, cx),
        Some(Err(why)) => note(ui, trouble(why)),
        Some(Ok(sizes)) => shown(ui, file, &pages, &sizes),
    }
}

fn places(sizes: &[Vec2], width: f32) -> Vec<Rect> {
    let mut top = AROUND;
    let place = |size: &Vec2| {
        let shape = if size.x > 0.0 { size.y / size.x } else { 1.4 };
        let page = Rect::from_min_size(pos2(AROUND, top), vec2(width, width * shape));
        top = page.bottom() + BETWEEN;
        page
    };
    sizes.iter().map(place).collect()
}

fn pixels(page: Rect, scale: f32) -> u32 {
    let shape = page.height() / page.width();
    let width = page.width() * scale;
    width.min(WIDEST).min(TALLEST / shape).round().max(1.0) as u32
}

fn shown(ui: &mut Ui, file: &FileView, pages: &Pages, sizes: &[Vec2]) {
    let (id, zoom, area) = Zoom::of(ui, &file.path).parts();
    let room = ui.available_width();
    let scale = ui.ctx().pixels_per_point();
    let shown = area.show_viewport(ui, |ui, view| {
        let width = ((room - 2.0 * AROUND) * zoom).max(40.0);
        let places = places(sizes, width);
        let bottom = places.last().map_or(0.0, Rect::bottom) + AROUND;
        let whole = vec2(width + 2.0 * AROUND, bottom);
        let (area, _) = ui.allocate_exact_size(whole, Sense::hover());
        let seen = places
            .iter()
            .enumerate()
            .filter(|(_, page)| page.intersects(view));
        let seen: Vec<(usize, Rect)> = seen.map(|(i, page)| (i, *page)).collect();
        let p = ui.painter();
        for (i, page) in &seen {
            let rect = page.translate(area.min.to_vec2());
            p.rect_filled(rect, 3, Color32::WHITE);
            if let Some(look) = pages.look(*i) {
                let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                p.image(look.id(), rect, all, Color32::WHITE);
            }
            let line = Stroke::new(1.0, color::border());
            p.rect_stroke(rect, 3, line, StrokeKind::Outside);
        }
        let wish = |i: usize| Wish {
            page: i,
            width: pixels(places[i], scale),
        };
        let after = seen.last().map(|(last, _)| last + 1);
        let after = after.filter(|next| *next < places.len());
        let before = seen.first().and_then(|(first, _)| first.checked_sub(1));
        let wanted = seen.iter().map(|(i, _)| *i).chain(after).chain(before);
        pages.want(wanted.map(wish).collect());
        let middle = view.center().y;
        let current = places
            .iter()
            .position(|page| page.bottom() + BETWEEN > middle);
        current.unwrap_or(places.len().saturating_sub(1)) + 1
    });
    Zoom::keep(ui, id, zoom, &shown);
    let seen = (shown.inner, sizes.len());
    let place = place_of_the_page(file);
    let before = ui.data_mut(|data| {
        let before = data.get_temp::<(usize, usize)>(place);
        data.insert_temp(place, seen);
        before
    });
    if before != Some(seen) {
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_stand_one_under_the_other() {
        let sizes = [vec2(100.0, 200.0), vec2(300.0, 150.0), Vec2::ZERO];
        let places = places(&sizes, 400.0);
        assert_eq!(places[0].size(), vec2(400.0, 800.0));
        assert_eq!(places[1].top(), places[0].bottom() + BETWEEN);
        assert_eq!(places[1].height(), 200.0);
        assert_eq!(places[2].height(), 560.0);
    }

    #[test]
    fn a_page_is_never_bigger_than_what_can_be_painted() {
        let page = |w, h| Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
        assert_eq!(pixels(page(400.0, 600.0), 1.5), 600);
        assert_eq!(pixels(page(4000.0, 6000.0), 1.5), 2600);
        assert_eq!(pixels(page(400.0, 80_000.0), 1.5), 40);
    }
}
