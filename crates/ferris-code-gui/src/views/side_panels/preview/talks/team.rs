use eframe::egui::{Frame, Id, Margin, ScrollArea, Ui};

use crate::state::store::OpenSession;
use crate::ui::text::selection;
use crate::views::ViewContext;
use crate::views::session::conversation::Offscreen;
use crate::views::shared::agents::letters::letter;
use crate::views::side_panels::preview::note;

pub(in crate::views::side_panels::preview) fn team(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    if open.letters.is_empty() {
        note(ui, "None");
        return;
    }
    let place = Id::unique(("letters of the team", open.summary.id.0));
    ScrollArea::vertical()
        .id_salt(place)
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            selection::zone(ui, place, |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(14, 16))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 18.0;
                        let offscreen = Offscreen::new(ui);
                        for (i, written) in open.letters.iter().enumerate() {
                            let mark = Some(written.text.len());
                            offscreen.show(ui, ("letter", i), mark, |ui| letter(ui, cx, written));
                        }
                    });
            });
        });
}
