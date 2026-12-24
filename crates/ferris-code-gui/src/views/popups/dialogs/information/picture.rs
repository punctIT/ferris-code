use eframe::egui::{
    self, Align, Align2, Frame, Id, Layout, Modal, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2, vec2,
};

use common::Picture;

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::images::pictures::{self, Detail};
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::popups::dialogs::RISE;
use crate::views::shared::content::pictures::fitted;

const AROUND: Vec2 = vec2(120.0, 150.0);
const ROUNDING: u8 = 12;
const ROW: f32 = 34.0;
const LEAST_ROW: f32 = 320.0;
const BUTTONS: f32 = 76.0;

pub(in crate::views::popups::dialogs) struct Shown {
    pub is_over: bool,
    pub wish: Option<Action>,
}

pub(in crate::views::popups::dialogs) fn show(
    ctx: &egui::Context,
    picture: &Picture,
    scenic: bool,
    t: f32,
) -> Shown {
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
            let whole = ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let path = pictures::path_of(ctx, picture);
                let p = ui.painter();
                pictures::paint(p, rect, path.as_deref(), Detail::Full, ROUNDING);
                let line = Stroke::new(1.0, color::border());
                p.rect_stroke(rect, ROUNDING, line, StrokeKind::Outside);
                let width = size.x.max(LEAST_ROW);
                let (row, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                under(ui, row, picture)
            });
            whole.inner
        });
    Shown {
        is_over: modal.should_close(),
        wish: modal.inner,
    }
}

fn under(ui: &mut Ui, row: Rect, picture: &Picture) -> Option<Action> {
    let p = ui.painter();
    let font = theme::sans(13.0);
    let room = row.width() - BUTTONS;
    let name = widgets::truncated(p, &picture.name, font, color::secondary(), room);
    let at = row.left_center() - vec2(0.0, name.size().y / 2.0);
    p.galley(at, name, color::secondary());
    let layout = Layout::right_to_left(Align::Center);
    let mut side = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    side.spacing_mut().item_spacing.x = 4.0;
    let mut button = |icon, label| {
        let button = IconButton::new(icon, label).size(ROW, 16.0);
        side.add(button).clicked()
    };
    let save = button(Icon::Save, "Save picture");
    let copy = button(Icon::Copy, "Copy picture");
    if save {
        Some(Action::SavePicture(picture.clone()))
    } else {
        copy.then(|| Action::CopyPicture(picture.clone()))
    }
}
