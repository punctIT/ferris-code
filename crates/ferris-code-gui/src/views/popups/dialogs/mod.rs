mod information;
mod permission;
mod remove_theme;
mod session;

use eframe::egui::{
    self, Align, Align2, Color32, Id, Label, Layout, Margin, Modal, RichText, Sense, Ui, Vec2, vec2,
};

use crate::state::{Action, Dialog, View};
use crate::ui::icons::{self, Icon};
use crate::ui::surfaces::glass::{self, Behind};
use crate::ui::theme::{self, color};
use crate::ui::{motion, widgets};
use crate::views::ViewContext;
use crate::views::popups::dialogs::session::{
    delete, delete_group, remove_workspace, rename, undo,
};

const WIDTH: f32 = 420.0;
const PADDING: i8 = 26;
const BADGE: f32 = 44.0;
const RISE: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Confirm,
    Cancel,
}

pub fn openness(ctx: &egui::Context, cx: &ViewContext<'_>) -> f32 {
    let asked = cx.state.dialog.is_some();
    motion::openness(
        ctx,
        Id::unique("dialog-open"),
        asked,
        cx.state.reduce_motion,
    )
}

pub fn show(ctx: &egui::Context, cx: &mut ViewContext<'_>) {
    let t = openness(ctx, cx);
    let behind = match cx.state.view {
        _ if cx.state.settings.open => Behind::Pane,
        View::NewSession => Behind::Beach,
        View::Session(_) | View::Workspaces => Behind::Page,
    };
    let scenic = behind == Behind::Beach;
    let mode = cx.choice().mode;
    let Some(dialog) = &mut cx.state.dialog else {
        return;
    };
    if let Dialog::Picture(shown) = dialog {
        let shown = information::picture::show(ctx, shown, scenic, t);
        cx.actions.extend(shown.wish);
        if shown.is_over {
            cx.state.dialog = None;
        }
        return;
    }
    let id = Id::unique("dialog");
    let lift = vec2(0.0, RISE * (1.0 - t));
    let area = Modal::default_area(id).anchor(Align2::CENTER_CENTER, lift);
    let modal = Modal::new(id)
        .area(area)
        .frame(glass::dialog(behind, t).inner_margin(Margin::same(PADDING)))
        .backdrop_color(glass::scrim(scenic, t))
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            ui.set_width(WIDTH.min(ctx.content_rect().width() - 96.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            match dialog {
                Dialog::Trust(workspace) => permission::trust::ask(ui, workspace, mode),
                Dialog::FullAuto { .. } => permission::full_auto::ask(ui),
                Dialog::Rename { title, focus, .. } => rename::ask(ui, title, focus),
                Dialog::Delete {
                    title, is_aside, ..
                } => delete::ask(ui, title, *is_aside),
                Dialog::DeleteGroup {
                    name,
                    sessions,
                    at_work,
                    pinned_stay,
                } => delete_group::ask(ui, name, sessions.len(), *at_work, *pinned_stay),
                Dialog::RemoveWorkspace {
                    name,
                    sessions,
                    at_work,
                    ..
                } => remove_workspace::ask(ui, name, sessions.len(), *at_work),
                Dialog::RemoveTheme { name, .. } => remove_theme::ask(ui, name),
                Dialog::Undo {
                    files, more_after, ..
                } => undo::ask(ui, *files, *more_after),
                Dialog::NotYet(what) => information::not_yet::show(ui, what),
                Dialog::PlanInUse(name) => information::plan_in_use::show(ui, name),
                Dialog::Picture(_) => None,
            }
        });
    glass::shine(ctx, modal.response.layer_id, modal.response.rect, t);
    let choice = match modal.inner {
        None if modal.should_close() => Some(Choice::Cancel),
        choice => choice,
    };
    if let Some(choice) = choice
        && let Some(dialog) = cx.state.dialog.take()
        && choice == Choice::Confirm
    {
        cx.act(match dialog {
            Dialog::Trust(workspace) => Action::TrustFolder(workspace),
            Dialog::FullAuto { as_usual } => Action::AllowFullAuto { as_usual },
            Dialog::Rename { session, title, .. } => Action::Rename { session, title },
            Dialog::Delete { session, .. } => Action::Delete(vec![session]),
            Dialog::DeleteGroup { sessions, .. } => Action::Delete(sessions),
            Dialog::RemoveWorkspace {
                folder, sessions, ..
            } => Action::RemoveWorkspace { folder, sessions },
            Dialog::RemoveTheme { id, .. } => Action::RemoveTheme(id),
            Dialog::Undo {
                session, message, ..
            } => Action::Undo { session, message },
            Dialog::NotYet(_) | Dialog::PlanInUse(_) | Dialog::Picture(_) => return,
        });
    }
}

fn heading(ui: &mut Ui, icon: Icon, tint: Color32, title: &str) {
    ui.vertical_centered(|ui| {
        let (badge, _) = ui.allocate_exact_size(Vec2::splat(BADGE), Sense::hover());
        let halo = tint.gamma_multiply(0.16);
        ui.painter()
            .circle_filled(badge.center(), BADGE / 2.0, halo);
        icons::paint(ui.painter(), badge.shrink(12.0), icon, tint);
    });
    ui.add_space(14.0);
    self::title(ui, title);
}

fn title(ui: &mut Ui, text: &str) {
    ui.vertical_centered(|ui| {
        let text = RichText::new(text).font(theme::medium(19.0));
        ui.label(text.color(color::text()));
    });
}

fn meaning(ui: &mut Ui, text: &str) {
    ui.vertical_centered(|ui| {
        let text = RichText::new(text).size(13.5).color(color::secondary());
        ui.add(Label::new(text).wrap());
    });
}

fn answers(ui: &mut Ui, confirm: impl FnOnce(&mut Ui, Vec2) -> bool) -> Option<Choice> {
    const GAP: f32 = 10.0;
    const HEIGHT: f32 = 40.0;
    ui.add_space(24.0);
    let row = vec2(ui.available_width(), HEIGHT);
    let each = vec2((row.x - GAP) / 2.0, HEIGHT);
    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let cancelled = widgets::Button::quiet("Cancel")
            .size(each)
            .show(ui)
            .clicked();
        let confirmed = confirm(ui, each);
        match (confirmed, cancelled) {
            (true, _) => Some(Choice::Confirm),
            (_, true) => Some(Choice::Cancel),
            _ => None,
        }
    })
    .inner
}
