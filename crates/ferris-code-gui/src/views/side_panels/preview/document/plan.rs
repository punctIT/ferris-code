use eframe::egui::{Frame, Id, Margin, Rect, ScrollArea, Ui, Vec2, pos2};

use crate::state::store::OpenSession;
use crate::state::{Action, PlanId};
use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::session::conversation;
use crate::views::shared::content::plans::words;
use crate::views::side_panels::preview::header;
use crate::views::side_panels::preview::{note, right_text};

const COLUMN: f32 = 720.0;

pub(in crate::views::side_panels::preview) fn plan(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    id: PlanId,
) {
    let Some(plan) = open.plan(id) else {
        note(ui, "This plan is no longer listed.");
        return;
    };
    let words = words(plan.call);
    let mut copy = false;
    header(ui, Some(Icon::List), "Plan", |ui, rect| {
        let middle = rect.center().y;
        let area = Rect::from_center_size(pos2(rect.right() - 21.0, middle), Vec2::splat(26.0));
        let button = IconButton::new(Icon::Copy, "Copy the plan").size(26.0, 14.0);
        copy = ui.put(area, button).clicked();
        right_text(ui, area.left() - 8.0, middle, words.text, words.tint)
    });
    if copy {
        cx.act(Action::Copy(plan.text.to_owned()));
    }
    ScrollArea::vertical()
        .id_salt(("preview-plan", open.summary.id.0, id))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            selection::zone(ui, Id::unique("plan"), |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(18, 18))
                    .show(ui, |ui| {
                        widgets::centered(ui, COLUMN, |ui| {
                            conversation::answer_text(ui, cx, plan.text);
                        });
                    });
            });
        });
}
