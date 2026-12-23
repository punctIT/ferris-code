use eframe::egui::{Id, Rect, ScrollArea, Ui, Vec2, scroll_area::ScrollAreaOutput};

const MOST: f32 = 5.0;

#[derive(Debug, Clone, Copy)]
struct Seen {
    zoom: f32,
    offset: Vec2,
}

pub(super) struct Zoom {
    id: Id,
    pub(super) zoom: f32,
    pub(super) area: ScrollArea,
}

impl Zoom {
    pub(super) fn of(ui: &Ui, path: &str) -> Self {
        let id = Id::unique(("zoom", path));
        let seen = ui.data(|data| data.get_temp::<Seen>(id)).unwrap_or(Seen {
            zoom: 1.0,
            offset: Vec2::ZERO,
        });
        let mut area = ScrollArea::both()
            .id_salt(("preview-zoomed", path))
            .auto_shrink([false, false]);
        let room = ui.available_rect_before_wrap();
        let zoom = zoomed(ui, room, seen.zoom);
        if zoom != seen.zoom {
            let pointer = ui.input(|input| input.pointer.hover_pos());
            let at = pointer.unwrap_or(room.center()) - room.min;
            area = area.scroll_offset(kept(seen.offset, at, zoom / seen.zoom));
        }
        Self { id, zoom, area }
    }

    pub(super) fn keep<R>(ui: &Ui, id: Id, zoom: f32, shown: &ScrollAreaOutput<R>) {
        let offset = shown.state.clamped_offset();
        ui.data_mut(|data| data.insert_temp(id, Seen { zoom, offset }));
    }

    pub(super) fn parts(self) -> (Id, f32, ScrollArea) {
        (self.id, self.zoom, self.area)
    }
}

fn zoomed(ui: &Ui, room: Rect, before: f32) -> f32 {
    if !ui.rect_contains_pointer(room) {
        return before;
    }
    let change = ui.input(eframe::egui::InputState::zoom_delta);
    (before * change).clamp(1.0, MOST)
}

fn kept(offset: Vec2, at: Vec2, ratio: f32) -> Vec2 {
    ((offset + at) * ratio - at).max(Vec2::ZERO)
}

#[cfg(test)]
mod tests {
    use eframe::egui::vec2;

    use super::*;

    #[test]
    fn what_is_under_the_pointer_stays_there() {
        let at = vec2(100.0, 50.0);
        let offset = kept(vec2(0.0, 200.0), at, 2.0);
        assert_eq!(offset, vec2(100.0, 450.0));
        assert_eq!(kept(offset, at, 0.5), vec2(0.0, 200.0));
        assert_eq!(kept(Vec2::ZERO, at, 0.5), Vec2::ZERO);
    }
}
