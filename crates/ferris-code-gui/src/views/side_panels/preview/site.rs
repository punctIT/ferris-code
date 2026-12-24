use eframe::egui::{
    Align, EmbeddedView, Id, Key, Layout, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, vec2,
};

use crate::platform::web::{Move, Trouble};
use crate::state::Action;
use crate::state::side_panels::preview::site::{Site, address_of};
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{IconButton, TextField, submitted};
use crate::views::ViewContext;
use crate::views::side_panels::preview::{HEADER, note};

pub const ROUNDING: u8 = 8;
pub(super) const AROUND: f32 = 6.0;
const BUTTON: f32 = 28.0;
const FIELD: f32 = 30.0;

pub fn view_id() -> Id {
    Id::unique("web-page")
}

pub(super) fn site(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let session = open.summary.id;
    let Some(site) = cx.state.preview.sites.get_mut(&session) else {
        return;
    };
    let actions = &mut *cx.actions;
    bar(ui, site, session.0, |action| actions.push(action));
    if site.refused_download {
        note(
            ui,
            "Files can't be downloaded here. Open the page in your browser.",
        );
    }
    match site.trouble {
        Some(Trouble::NoEngine) => note(ui, "Web pages can't be shown here."),
        Some(Trouble::Stopped) => note(ui, "The page stopped working."),
        None if site.address.is_empty() => {}
        None => page(ui, site.whole_window),
    }
}

fn bar(ui: &mut Ui, site: &mut Site, salt: u64, mut act: impl FnMut(Action)) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let line = Stroke::new(1.0, color::border());
    ui.painter()
        .hline(rect.x_range(), rect.bottom() - 0.5, line);
    let place = UiBuilder::new()
        .id_salt(("site-bar", salt))
        .max_rect(rect.shrink2(vec2(8.0, 0.0)))
        .layout(Layout::left_to_right(Align::Center));
    let ui = &mut ui.new_child(place);
    ui.spacing_mut().item_spacing.x = 2.0;
    let has_page = !site.address.is_empty();

    let mut step = |ui: &mut Ui, icon, label, enabled, step| {
        if button(ui, icon, label, enabled) {
            act(Action::StepInSite(step));
        }
    };
    step(ui, Icon::Back, "Back", site.back, Move::Back);
    step(ui, Icon::Forward, "Forward", site.forward, Move::Forward);
    if site.busy {
        step(ui, Icon::Close, "Stop loading", true, Move::Stop);
    } else {
        step(ui, Icon::Retry, "Load again", has_page, Move::Reload);
    }
    ui.add_space(4.0);
    let width = ui.available_width() - BUTTON - 6.0;
    let slot = vec2(width, FIELD);
    let typed = ui.allocate_ui(slot, |ui| field(ui, site, salt)).inner;
    if let Some(address) = typed {
        act(Action::OpenSite(address));
    }
    ui.add_space(4.0);
    if button(ui, Icon::Outside, "Open in your browser", has_page) {
        act(Action::OpenOutside(site.address.clone()));
    }
}

fn button(ui: &mut Ui, icon: Icon, label: &'static str, enabled: bool) -> bool {
    let button = IconButton::new(icon, label).size(BUTTON, 15.0);
    if enabled {
        return ui.add(button).clicked();
    }
    ui.add_enabled(false, button.color(color::disabled()));
    false
}

fn field(ui: &mut Ui, site: &mut Site, salt: u64) -> Option<String> {
    let choose = std::mem::take(&mut site.choose_typed);
    let field = TextField::new("Address")
        .hint("Search or type an address")
        .font(theme::sans(13.0))
        .id(Id::unique(("site-address", salt)))
        .height(FIELD)
        .select_all(choose)
        .show(ui, &mut site.typed);
    if field.gained_focus() && !choose {
        site.choose_typed = true;
    }
    if submitted(ui, &field) {
        return address_of(&site.typed);
    }
    let leaves = field.lost_focus() || ui.input(|i| i.key_pressed(Key::Escape));
    if leaves && !field.has_focus() && !site.address.is_empty() {
        site.typed.clone_from(&site.address);
    }
    None
}

fn page(ui: &mut Ui, whole_window: bool) {
    let view = EmbeddedView::new(view_id()).above();
    if whole_window {
        let window = ui.ctx().content_rect();
        let mut whole = ui.new_child(UiBuilder::new().max_rect(window));
        whole.set_clip_rect(window);
        view.show_in(&whole, window);
        return;
    }
    let room = ui.available_rect_before_wrap();
    let room = Rect::from_min_max(room.min, room.max.max(room.min + Vec2::splat(1.0)));
    let area = room.shrink(AROUND);
    ui.painter().rect_filled(area, ROUNDING, color::bg());
    view.show_in(ui, area);
}
