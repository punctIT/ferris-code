use eframe::egui::{
    self, Align2, Frame, Id, Modal, RichText, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use common::Picture;

use crate::ui::pictures::{self, Detail};
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::views::popups::dialogs::RISE;
use crate::views::shared::pictures::fitted;

const AROUND: Vec2 = vec2(120.0, 150.0);
const ROUNDING: u8 = 12;

pub(super) fn show(ctx: &egui::Context, picture: &Picture, scenic: bool, t: f32) -> bool {
    let id = Id::unique("picture");
    let lift = vec2(0.0, RISE * (1.0 - t));
    let area = Modal::default_area(id).anchor(Align2::CENTER_CENTER, lift);
    let modal = Modal::new(id)
        .area(area)
        .frame(Frame::NONE)
        .backdrop_color(glass::scrim(scenic, t))
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            ui.spacing_mut().item_spacing.y = 12.0;
            let size = fitted(picture, ctx.content_rect().size() - AROUND);
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let path = pictures::path_of(ctx, picture);
                let p = ui.painter();
                pictures::paint(p, rect, path.as_deref(), Detail::Full, ROUNDING);
                let line = Stroke::new(1.0, color::border());
                p.rect_stroke(rect, ROUNDING, line, StrokeKind::Outside);
                let name = RichText::new(&picture.name).font(theme::sans(13.0));
                ui.label(name.color(color::secondary()));
            });
        });
    modal.should_close()
}
