use eframe::egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::ui::theme::{self, color};
use crate::views::ViewContext;

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &ViewContext<'_>) {
    let send: &[&str] = if cx.state.prefs.send_with_enter {
        &["Enter"]
    } else {
        &["Ctrl", "Enter"]
    };
    let newline: &[&str] = if cx.state.prefs.send_with_enter {
        &["Shift", "Enter"]
    } else {
        &["Enter"]
    };
    let rows: [(&str, &[&str]); 12] = [
        ("Search sessions", &["Ctrl", "K"]),
        ("New session", &["Ctrl", "N"]),
        ("Rename the session", &["F2"]),
        ("Show or hide the sidebar", &["Ctrl", "B"]),
        ("Open settings", &["Ctrl", ","]),
        ("Send a message", send),
        ("New line in a message", newline),
        ("Ask for an agent in a message", &["@"]),
        ("Commands and skills", &["/"]),
        ("Cycle permission mode", &["Shift", "Tab"]),
        ("Stop the agent", &["Esc"]),
        ("Quit", &["Ctrl", "Q"]),
    ];
    for (label, keys) in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let p = ui.painter();
        p.text(
            pos2(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::sans(14.0),
            color::text(),
        );
        let mut right = rect.right();
        for key in keys.iter().rev() {
            let g = p.layout_no_wrap((*key).to_owned(), theme::mono(12.0), color::secondary());
            let cap = Rect::from_min_max(
                pos2(right - g.size().x - 16.0, rect.center().y - 12.0),
                pos2(right, rect.center().y + 12.0),
            );
            p.rect_filled(cap, 6, color::sidebar());
            p.rect_stroke(
                cap,
                6,
                Stroke::new(1.0, color::input_border()),
                StrokeKind::Inside,
            );
            p.galley(
                pos2(cap.left() + 8.0, cap.center().y - g.size().y / 2.0),
                g,
                color::secondary(),
            );
            right = cap.left() - 5.0;
        }
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, color::divider()),
        );
    }
}
