use eframe::egui::{Align, Layout, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

pub fn centered<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let outer = ui.available_rect_before_wrap();
    let width = outer.width().min(max_width).max(0.0);
    let rect = Rect::from_min_size(
        pos2(outer.center().x - width / 2.0, outer.top()),
        vec2(width, outer.height().max(0.0)),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_width(width);
            add(ui)
        },
    )
    .inner
}

pub fn gap(ui: &mut Ui, height: f32) {
    ui.allocate_exact_size(Vec2::new(0.0, height), Sense::hover());
}
