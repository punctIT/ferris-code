use eframe::egui::{
    self, Color32, Id, Rect, Response, Role, Sense, Stroke, Ui, Vec2, ViewportCommand, WidgetInfo,
    pos2, vec2,
};

use crate::ui::theme::color;

pub(super) const CONTROL_W: f32 = 46.0;

pub(super) fn toggle_maximized(ctx: &egui::Context) {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

pub(super) fn window_controls(ui: &mut Ui, rect: Rect) {
    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    for (i, control) in [Control::Minimize, Control::Maximize, Control::Close]
        .into_iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(rect.left() + i as f32 * CONTROL_W, rect.top()),
            vec2(CONTROL_W, rect.height()),
        );
        let label = match control {
            Control::Minimize => "Minimize",
            Control::Maximize if maximized => "Restore",
            Control::Maximize => "Maximize",
            Control::Close => "Close",
        };
        let resp = ui.interact(r, Id::unique(("window-control", i)), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        paint_control(ui, &resp, control, maximized);
        if resp.clicked() {
            let cmd = match control {
                Control::Minimize => ViewportCommand::Minimized(true),
                Control::Maximize => ViewportCommand::Maximized(!maximized),
                Control::Close => ViewportCommand::Close,
            };
            ui.ctx().send_viewport_cmd(cmd);
        }
    }
}

fn paint_control(ui: &Ui, resp: &Response, control: Control, maximized: bool) {
    let p = ui.painter();
    let close = control == Control::Close;
    let pressed = resp.is_pointer_button_down_on();
    if resp.hovered() {
        let bg = match (close, pressed) {
            (true, false) => Color32::from_rgb(0xC4, 0x2B, 0x1C),
            (true, true) => Color32::from_rgb(0x94, 0x23, 0x17),
            (false, false) => color::strong().gamma_multiply(0.06),
            (false, true) => color::strong().gamma_multiply(0.035),
        };
        p.rect_filled(resp.rect, 0, bg);
    }
    let fg = if close && resp.hovered() {
        Color32::WHITE
    } else {
        color::text_row()
    };
    let stroke = Stroke::new(1.0, fg);
    let c = resp.rect.center();
    let s = 5.0;
    match control {
        Control::Minimize => {
            p.hline((c.x - s)..=(c.x + s), c.y + 0.5, stroke);
        }
        Control::Maximize if maximized => {
            let back = Rect::from_min_size(pos2(c.x - s + 2.0, c.y - s), Vec2::splat(8.0));
            let front = Rect::from_min_size(pos2(c.x - s, c.y - s + 2.0), Vec2::splat(8.0));
            p.line_segment([back.left_top(), back.right_top()], stroke);
            p.line_segment([back.right_top(), back.right_bottom()], stroke);
            p.rect_stroke(front, 1, stroke, egui::StrokeKind::Inside);
        }
        Control::Maximize => {
            let r = Rect::from_center_size(c, Vec2::splat(2.0 * s));
            p.rect_stroke(r, 1, stroke, egui::StrokeKind::Inside);
        }
        Control::Close => {
            p.line_segment([pos2(c.x - s, c.y - s), pos2(c.x + s, c.y + s)], stroke);
            p.line_segment([pos2(c.x + s, c.y - s), pos2(c.x - s, c.y + s)], stroke);
        }
    }
}
