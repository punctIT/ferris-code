use eframe::egui::{Align2, Frame, Margin, Pos2, Sense, Stroke, Ui, Vec2};

use common::{Task, TaskState};

use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};

pub(super) fn task_list(ui: &mut Ui, tasks: &[Task], time: f64, reduce: bool) {
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for task in tasks {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
                let p = ui.painter();
                let c = Pos2::new(rect.left() + 8.0, rect.center().y);
                let fg = match task.state {
                    TaskState::Done => {
                        widgets::check_badge(p, c, 8.0);
                        color::muted()
                    }
                    TaskState::Active => {
                        widgets::spinner(p, c, 6.8, time, reduce);
                        color::text()
                    }
                    TaskState::Pending => {
                        p.circle_stroke(c, 6.8, Stroke::new(1.5, color::input_border()));
                        color::secondary()
                    }
                };
                p.text(
                    Pos2::new(rect.left() + 16.0 + 10.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &task.label,
                    theme::sans(14.0),
                    fg,
                );
            }
        });
}
