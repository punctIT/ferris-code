use eframe::egui::{Id, Sense, Ui, UiBuilder};

pub fn fold(ui: &mut Ui, id: Id, openness: f32, body: impl FnOnce(&mut Ui)) {
    if openness <= 0.0 {
        return;
    }
    let place = ui.available_rect_before_wrap();
    let mut inside = ui.new_child(UiBuilder::new().scope_id(id).max_rect(place));
    if openness < 1.0 {
        let known: f32 = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        inside.shrink_clip_rect(place.with_max_y(place.top() + known * openness));
        inside.multiply_opacity(openness);
    }
    body(&mut inside);
    let height = inside.min_rect().height();
    ui.data_mut(|data| data.insert_temp(id, height));
    let shown = place.with_max_y(place.top() + height * openness);
    ui.allocate_rect(shown, Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, vec2};

    #[test]
    fn what_is_below_follows_the_list() {
        let ctx = Context::default();
        let taken = |openness: f32| {
            let mut taken = 0.0;
            let mut frame = ctx.run_ui(RawInput::default(), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let top = ui.cursor().top();
                fold(ui, Id::unique("list"), openness, |ui| {
                    ui.allocate_exact_size(vec2(10.0, 120.0), Sense::hover());
                });
                taken = ui.cursor().top() - top;
            });
            frame.textures_delta.clear();
            taken
        };
        assert_eq!(taken(0.0), 0.0);
        assert_eq!(taken(0.5), 60.0);
        assert_eq!(taken(1.0), 120.0);
    }
}
