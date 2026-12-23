use eframe::egui::{Align, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2, vec2};

use common::ChangedBy;

use crate::state::{Action, PreviewKind};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::Button;
use crate::views::ViewContext;

const BUTTON: Vec2 = vec2(78.0, 28.0);
const ROOM_FOR_BOTH: f32 = 300.0;

pub(in crate::views::session::conversation) fn changed_files(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    changed: ChangedBy,
    busy: bool,
) {
    Frame::new()
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(10)
        .inner_margin(Margin {
            left: 14,
            right: 8,
            top: 8,
            bottom: 8,
        })
        .show(ui, |ui| {
            let size = vec2(ui.available_width(), BUTTON.y);
            let roomy = size.x >= ROOM_FOR_BOTH;
            ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::paint(ui.painter(), mark, Icon::Diff, color::muted());
                let text = match changed.files {
                    1 => "1 file changed".to_owned(),
                    files => format!("{files} files changed"),
                };
                let text = RichText::new(text).font(theme::medium(13.5));
                ui.label(text.color(color::text_row()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let undo = Button::quiet("Undo").size(BUTTON).enabled(!busy);
                    if undo.show(ui).clicked() {
                        cx.act(Action::AskToUndo(changed.message));
                    }
                    if roomy && Button::quiet("Review").size(BUTTON).show(ui).clicked() {
                        cx.act(Action::OpenPreview(PreviewKind::Changes));
                    }
                });
            });
        });
}
