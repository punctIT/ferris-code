use eframe::egui::{Sense, Ui, pos2, vec2};

use common::{ModelInfo, PlanInfo, PlanState, ProviderInfo, SignInStep};

use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Button};
use crate::views::ViewContext;
use crate::views::settings::controls::{note, section, setting};
use crate::views::settings::providers::detail::status;
use crate::views::settings::providers::list::placeholder;
use crate::views::settings::providers::models::model_row;
use crate::views::settings::providers::{models_of, set_enabled};

const ABOUT: &str = if cfg!(windows) {
    "Use a plan you already pay for, without an API key. You sign in on the page of the provider, and the sign-in is kept in Windows Credential Manager."
} else {
    "Use a plan you already pay for, without an API key. You sign in on the page of the provider, and the sign-in is kept in the password store of your system."
};
const WAITING: &str = "Finish the sign-in in your browser";

pub(super) fn plans(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    note(ui, ABOUT);
    if !cx.store.ready() {
        placeholder(ui, cx);
        return;
    }
    for info in &cx.store.providers {
        if let Some(plan) = &info.plan {
            one(ui, cx, info, plan);
        }
    }
}

fn one(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo, plan: &PlanInfo) {
    let step = |step| Action::SignInProvider {
        kind: info.kind,
        step,
    };
    let title = format!("Use your {} plan", info.name);
    match &plan.state {
        PlanState::Out => {
            let label = format!("Continue with {}", info.name);
            setting(ui, &title, &plan.about, 190.0, |ui| {
                if Button::strong(&label).show(ui).clicked() {
                    cx.act(step(SignInStep::Start));
                }
            });
            status(ui, cx, info);
        }
        PlanState::SigningIn => {
            setting(ui, &title, &plan.about, 190.0, |ui| {
                if Button::quiet("Stop waiting").show(ui).clicked() {
                    cx.act(step(SignInStep::GiveUp));
                }
            });
            waiting(ui, cx);
        }
        PlanState::In { who } => {
            setting(ui, &title, &plan.about, 60.0, |ui| {
                if widgets::toggle(ui, info.enabled, &title).clicked() {
                    set_enabled(cx, info, !info.enabled);
                }
            });
            let account = who.as_deref().unwrap_or("Signed in");
            let about = format!("Your {} account", info.name);
            setting(ui, account, &about, 240.0, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if Button::quiet("Sign out").show(ui).clicked() {
                    cx.act(step(SignInStep::Leave));
                }
                if let Some(page) = &info.usage_page
                    && Button::quiet("Manage usage").show(ui).clicked()
                {
                    cx.act(Action::OpenOutside(page.clone()));
                }
            });
            status(ui, cx, info);
            models(ui, cx, info);
        }
    }
}

fn waiting(ui: &mut Ui, cx: &ViewContext<'_>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let p = ui.painter();
    let mark = pos2(rect.left() + 7.0, rect.center().y);
    widgets::pulse(p, mark, cx.time, cx.state.reduce_motion);
    let (font, tint) = (theme::sans(13.0), color::secondary());
    let line = widgets::truncated(p, WAITING, font, tint, rect.width() - 22.0);
    let at = pos2(rect.left() + 22.0, rect.center().y - line.size().y / 2.0);
    p.galley(at, line, tint);
}

fn models(ui: &mut Ui, cx: &ViewContext<'_>, info: &ProviderInfo) {
    let models: Vec<&ModelInfo> = models_of(cx, info.kind).collect();
    if models.is_empty() {
        return;
    }
    section(ui, "models");
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, model) in models.iter().enumerate() {
        model_row(ui, model, &model.id, i + 1 == models.len());
    }
}
