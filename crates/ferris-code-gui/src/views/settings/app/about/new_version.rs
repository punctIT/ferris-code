use eframe::egui::{
    Align, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui, UiBuilder, Vec2, vec2,
};

use common::{Lookup, Release, ReleaseInfo};

use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Button};
use crate::views::ViewContext;
use crate::views::session::conversation::answer_text;
use crate::views::settings::controls::{section, setting};

const THIS: &str = env!("CARGO_PKG_VERSION");
const NOTES: f32 = 200.0;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let info = cx.store.releases.clone();
    section(ui, "updates");
    if let Some(release) = &info.newer {
        ui.add_space(6.0);
        card(ui, cx, release);
        ui.add_space(6.0);
    }
    setting(
        ui,
        "Look for new versions",
        &wording(&info, cx.store.online()),
        200.0,
        |ui| {
            if widgets::toggle(ui, info.watched, "Look for new versions").clicked() {
                cx.act(Action::WatchReleases(!info.watched));
            }
            ui.add_space(14.0);
            let ready = info.lookup != Lookup::Running && cx.store.online();
            let look = Button::quiet("Check now").enabled(ready).show(ui);
            if look.clicked() && ready {
                cx.act(Action::LookForRelease);
            }
        },
    );
}

fn wording(info: &ReleaseInfo, online: bool) -> String {
    let now = match &info.lookup {
        _ if !online => "Unavailable for now.",
        Lookup::Running => "Checking…",
        Lookup::Failed(problem) => problem,
        Lookup::Done if info.newer.is_none() => "You have the latest version.",
        Lookup::Done | Lookup::Never => "",
    };
    let usual = "Asks GitHub once a day, without sending anything about you.";
    match now {
        "" => usual.to_owned(),
        now => format!("{now} {usual}"),
    }
}

fn card(ui: &mut Ui, cx: &mut ViewContext<'_>, release: &Release) {
    let tint = color::accent();
    Frame::new()
        .fill(tint.gamma_multiply(0.07))
        .stroke(Stroke::new(1.0, tint.gamma_multiply(0.45)))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            head(ui, cx, release);
            if release.notes.is_empty() {
                return;
            }
            ui.add_space(14.0);
            widgets::divider(ui, 0.0);
            ui.add_space(14.0);
            ScrollArea::vertical()
                .id_salt(("release-notes", &release.version))
                .max_height(NOTES)
                .auto_shrink([false, true])
                .show(ui, |ui| answer_text(ui, cx, &release.notes));
        });
}

fn head(ui: &mut Ui, cx: &mut ViewContext<'_>, release: &Release) {
    let size = vec2(ui.available_width(), 42.0);
    let (_, rect) = ui.allocate_space(size);
    let side = |layout: Layout| UiBuilder::new().max_rect(rect).layout(layout);
    ui.scope_builder(side(Layout::top_down(Align::Min)), |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let title = format!("Version {} is out", release.version);
        let title = RichText::new(title).font(theme::medium(16.0));
        ui.label(title.color(color::text()));
        let yours = format!("You have {THIS}");
        ui.label(
            RichText::new(yours)
                .font(theme::sans(12.5))
                .color(color::muted()),
        );
    });
    ui.scope_builder(side(Layout::right_to_left(Align::Center)), |ui| {
        if Button::accent("Get it").show(ui).clicked() {
            cx.act(Action::OpenOutside(release.page.clone()));
        }
    });
}
