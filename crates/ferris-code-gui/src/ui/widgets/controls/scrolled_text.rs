use eframe::egui::{Id, ScrollArea, Ui};

const AT_REST: f32 = 0.45;
const BAR: f32 = 8.0;

pub fn scrolled_text<T>(
    ui: &mut Ui,
    id: Id,
    most_height: f32,
    content: impl FnOnce(&mut Ui) -> T,
) -> T {
    let usual = ui.spacing().scroll;
    let scroll = &mut ui.spacing_mut().scroll;
    scroll.dormant_handle_opacity = AT_REST;
    scroll.floating_allocated_width = BAR;
    let shown = ScrollArea::vertical()
        .id_salt(id)
        .max_height(most_height)
        .min_scrolled_height(most_height)
        .show(ui, content);
    ui.spacing_mut().scroll = usual;
    shown.inner
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Pos2, RawInput, Rect, TextEdit, vec2};

    use super::*;

    const MOST: f32 = 180.0;

    fn height_of(lines: usize) -> f32 {
        let mut height = 0.0;
        let window = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let input = RawInput {
            screen_rect: Some(window),
            ..RawInput::default()
        };
        let mut shown = Context::default().run_ui(input, |ui| {
            let mut text = vec!["line"; lines].join("\n");
            let before = ui.cursor().top();
            scrolled_text(ui, Id::unique("text"), MOST, |ui| {
                ui.add(TextEdit::multiline(&mut text).desired_rows(2));
            });
            height = ui.cursor().top() - before;
        });
        shown.textures_delta.clear();
        height
    }

    #[test]
    fn a_long_text_scrolls_instead_of_growing() {
        assert!(height_of(2) < height_of(5) && height_of(5) < MOST);
        assert!((height_of(80) - height_of(400)).abs() < 0.5);
        assert!(height_of(400) < MOST + 12.0);
    }
}
