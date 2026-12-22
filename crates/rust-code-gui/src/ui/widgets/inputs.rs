use eframe::egui::{
    self, Color32, CursorIcon, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo,
};

use crate::ui::theme::{self, color};

pub fn toggle(ui: &mut Ui, on: bool, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, label));
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id, on, if ui.is_enabled() { 0.16 } else { 0.0 });
    if ui.is_rect_visible(rect) {
        let off_bg = if resp.hovered() {
            color::input_border()
        } else {
            color::selected()
        };
        let bg = lerp_color(off_bg, color::accent(), t);
        let p = ui.painter();
        p.rect_filled(rect, 11, bg);
        p.rect_stroke(
            rect,
            11,
            Stroke::new(1.0, lerp_color(color::input_border(), color::accent(), t)),
            StrokeKind::Inside,
        );
        let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
        let knob = lerp_color(color::secondary(), Color32::WHITE, t);
        p.circle_filled(Pos2::new(x, rect.center().y), 8.0, knob);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn choice(ui: &mut Ui, id_salt: &str, options: &[&str], selected: usize) -> Option<usize> {
    let font = theme::sans(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|o| {
            ui.painter()
                .layout_no_wrap((*o).to_owned(), font.clone(), color::text())
                .size()
                .x
                + 24.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 32.0), Sense::hover());
    let id = ui.make_persistent_id(("choice", id_salt));
    let at = ui.ctx().animate_value_with_time(id, selected as f32, 0.16);
    let p = ui.painter().clone();
    p.rect_filled(rect, 9, color::sidebar());
    p.rect_stroke(
        rect,
        9,
        Stroke::new(1.0, color::border()),
        StrokeKind::Inside,
    );
    let mut lefts = Vec::with_capacity(widths.len());
    let mut x = rect.left() + 3.0;
    for w in &widths {
        lefts.push(x);
        x += w;
    }
    let lo = (at.floor() as usize).min(widths.len() - 1);
    let hi = (lo + 1).min(widths.len() - 1);
    let f = at - lo as f32;
    let hl_left = egui::lerp(lefts[lo]..=lefts[hi], f);
    let hl_w = egui::lerp(widths[lo]..=widths[hi], f);
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(hl_left, rect.top() + 3.0),
            Vec2::new(hl_w, rect.height() - 6.0),
        ),
        7,
        color::segment_on(),
    );
    let mut picked = None;
    for (i, option) in options.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(lefts[i], rect.top()),
            Vec2::new(widths[i], rect.height()),
        );
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, i == selected, *option));
        let fg = if i == selected {
            color::text()
        } else if resp.hovered() {
            color::secondary()
        } else {
            color::muted()
        };
        p.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            *option,
            font.clone(),
            fg,
        );
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && i != selected {
            picked = Some(i);
        }
    }
    picked
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}
