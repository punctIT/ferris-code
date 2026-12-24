use eframe::egui::{Frame, Margin, Pos2, Sense, Stroke, Ui, Vec2};

use common::{Task, TaskState};

use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets;

pub(super) fn task_list(ui: &mut Ui, tasks: &[Task], time: Option<f64>, reduce: bool) {
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, task) in tasks.iter().enumerate() {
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
                        match time {
                            Some(time) => widgets::spinner(p, c, 6.8, time, reduce),
                            None => {
                                let ring = Stroke::new(1.5, color::muted());
                                p.circle(c, 6.8, color::border(), ring);
                            }
                        }
                        color::text()
                    }
                    TaskState::Pending => {
                        p.circle_stroke(c, 6.8, Stroke::new(1.5, color::input_border()));
                        color::secondary()
                    }
                };
                let left = rect.left() + 26.0;
                let font = theme::sans(14.0);
                let label = widgets::truncated(p, &task.label, font, fg, rect.right() - left);
                let cut = label.elided;
                let top = rect.center().y - label.size().y / 2.0;
                let (id, at) = (ui.make_persistent_id(("task", i)), Pos2::new(left, top));
                let row = selection::words(ui, id, rect.with_min_x(left), at, label, fg);
                if cut {
                    row.on_hover_text(&task.label);
                }
            }
        });
}
