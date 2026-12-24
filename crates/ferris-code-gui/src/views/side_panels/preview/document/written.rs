use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui::{Frame, Id, Margin, ScrollArea, Ui};

use common::{FileView, Piece};

use crate::ui::text::selection;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::piece;

const COLUMN: f32 = 720.0;
const BETWEEN: f32 = 14.0;
const NEARBY: f32 = 400.0;

#[derive(Default)]
struct Measured {
    version: u64,
    width: f32,
    heights: Vec<f32>,
}

impl Measured {
    fn start(&mut self, version: u64, width: f32, count: usize) {
        if self.version != version || self.width != width || self.heights.len() != count {
            *self = Self {
                version,
                width,
                heights: vec![0.0; count],
            };
        }
    }
}

pub(super) fn written(ui: &mut Ui, cx: &mut ViewContext<'_>, file: &FileView, pieces: &[Piece]) {
    let measured = Id::unique(("measured-document", &file.path));
    let measured = ui.data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Measured>>>(measured)
            .clone()
    });
    let mut measured = measured.lock().unwrap_or_else(PoisonError::into_inner);
    ScrollArea::vertical()
        .id_salt(("preview-document", &file.path))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            selection::zone(ui, Id::unique("document"), |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(18, 18))
                    .show(ui, |ui| {
                        widgets::centered(ui, COLUMN, |ui| {
                            ui.spacing_mut().item_spacing.y = BETWEEN;
                            measured.start(file.version, ui.available_width(), pieces.len());
                            let held = selection::is_held(ui.ctx());
                            let seen = ui.clip_rect().expand(NEARBY).y_range();
                            for (i, (part, height)) in
                                pieces.iter().zip(&mut measured.heights).enumerate()
                            {
                                let top = ui.cursor().top();
                                let is_far = top > seen.max || top + *height < seen.min;
                                if *height > 0.0 && is_far && !held {
                                    ui.add_space(*height);
                                    continue;
                                }
                                piece(ui, cx, i, part);
                                *height = ui.cursor().top() - top;
                            }
                        });
                    });
            });
        });
}
