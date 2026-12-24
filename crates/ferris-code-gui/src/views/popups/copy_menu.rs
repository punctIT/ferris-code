use eframe::egui::{Context, Id, LayerId, Popup, SetOpenCommand};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::surfaces::glass;
use crate::ui::text::selection::{self, CopyMenu};
use crate::ui::theme::color;
use crate::ui::widgets::MenuRow;
use crate::views::ViewContext;

const WIDTH: f32 = 200.0;

pub fn show(ctx: &Context, cx: &mut ViewContext<'_>) {
    let Some(menu) = selection::menu(ctx) else {
        return;
    };
    let id = Id::unique("copy-menu");
    let rows = rows(&menu);
    if rows.is_empty() || (!menu.is_new && !Popup::is_id_open(ctx, id)) {
        selection::close_menu(ctx);
        return;
    }
    let opens = menu.is_new.then_some(SetOpenCommand::Bool(true));
    Popup::new(id, ctx.clone(), menu.at, LayerId::background())
        .open_memory(opens)
        .width(WIDTH)
        .frame(glass::menu())
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (what, keys, text) in rows {
                let mut row = MenuRow::new(what).icon(Icon::Copy, color::secondary());
                if let Some(keys) = keys {
                    row = row.note(keys);
                }
                if row.show(ui).clicked() {
                    cx.act(Action::Copy(text.to_owned()));
                }
            }
        });
}

fn rows(menu: &CopyMenu) -> Vec<(&'static str, Option<&'static str>, &str)> {
    let selected = menu.selected.as_deref();
    let selected = selected.map(|text| ("Copy", Some("Ctrl C"), text));
    let offers = menu.offers.iter();
    let offers = offers.map(|(what, text)| (*what, None, text.as_str()));
    selected.into_iter().chain(offers).collect()
}
