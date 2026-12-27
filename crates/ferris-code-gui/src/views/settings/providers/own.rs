use eframe::egui::{Id, Label, RichText, Ui};

use common::{ModelInfo, ProviderInfo, ProviderStatus, Speaks};

use crate::state::{Action, OwnForm};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, TextField, submitted};
use crate::views::ViewContext;
use crate::views::settings::controls::keys::{key_field, saved_key};
use crate::views::settings::controls::{note, section};
use crate::views::settings::providers::detail::{status, turn_on_or_off};
use crate::views::settings::providers::models::model_row;
use crate::views::settings::providers::models_of;

const LONGEST_NAME: usize = 40;
const UNCLEAR_CONTEXT: &str = "Write the context as a number, such as 128k.";

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, mut form: OwnForm) {
    let store = cx.store;
    let info = form.instead_of.and_then(|kind| store.provider(kind));
    if form.instead_of.is_some() && info.is_none() {
        cx.state.settings.back();
        return;
    }
    let before = form.clone();
    if let Some(info) = info {
        turn_on_or_off(ui, cx, info);
    }
    ui.add_space(8.0);
    let mut enter = fields(ui, &mut form);
    enter |= key(ui, cx, info);
    ui.add_space(8.0);
    enter |= models(ui, &mut form);
    ui.add_space(8.0);
    enter |= window(ui, &mut form);
    if form != before {
        form.problem = None;
    }
    ui.add_space(12.0);
    if buttons(ui, cx, &mut form, info, enter) {
        return;
    }
    if let Some(problem) = problem(&form, info) {
        ui.add_space(6.0);
        let problem = RichText::new(problem).font(theme::sans(13.0));
        ui.add(Label::new(problem.color(color::red())).wrap());
    }
    cx.state.settings.own = Some(form);
    if let Some(info) = info {
        found(ui, cx, info);
    }
}

fn fields(ui: &mut Ui, form: &mut OwnForm) -> bool {
    section(ui, "name");
    let name = TextField::new("Name")
        .hint("My server")
        .longest(LONGEST_NAME)
        .show(ui, &mut form.name);
    if std::mem::take(&mut form.focus) {
        name.request_focus();
    }
    ui.add_space(8.0);
    section(ui, "address");
    let address = TextField::new("Address")
        .hint(match form.speaks {
            Speaks::OpenAi => "https://ai.example.com/v1",
            Speaks::Claude => "https://ai.example.com",
        })
        .font(theme::mono(13.0))
        .show(ui, &mut form.address);
    ui.add_space(8.0);
    section(ui, "works like");
    let names = Speaks::ALL.map(Speaks::label);
    let chosen = Speaks::ALL.iter().position(|one| *one == form.speaks);
    let picked = widgets::choice(ui, "own-speaks", &names, chosen.unwrap_or_default());
    if let Some(picked) = picked {
        form.speaks = Speaks::ALL[picked];
    }
    note(ui, "Most providers and servers work like OpenAI.");
    ui.add_space(8.0);
    submitted(ui, &name) | submitted(ui, &address)
}

fn key(ui: &mut Ui, cx: &mut ViewContext<'_>, info: Option<&ProviderInfo>) -> bool {
    section(ui, "api key");
    let saved = info.and_then(|info| info.key_hint.as_ref().map(|key| (info.kind, key)));
    let hint = match saved {
        Some(_) => "Paste a new key to replace the saved one",
        None => "Only if it asks for one",
    };
    let enter = key_field(ui, &mut cx.state.settings, hint);
    if let Some((kind, key)) = saved
        && saved_key(ui, key)
    {
        cx.act(Action::ForgetProviderKey(kind));
    }
    enter
}

fn models(ui: &mut Ui, form: &mut OwnForm) -> bool {
    section(ui, "models");
    let field = TextField::new("Models")
        .hint("Found by themselves")
        .font(theme::mono(13.0))
        .show(ui, &mut form.models);
    note(
        ui,
        "Write them only if they aren't found, or to keep just a few. Put a comma between them.",
    );
    submitted(ui, &field)
}

fn window(ui: &mut Ui, form: &mut OwnForm) -> bool {
    section(ui, "context");
    let field = TextField::new("Context")
        .hint("Found by itself")
        .font(theme::mono(13.0))
        .show(ui, &mut form.window);
    note(
        ui,
        "How many tokens its models can read, such as 128k. Write it only if it isn't found.",
    );
    submitted(ui, &field)
}

fn problem<'a>(form: &'a OwnForm, info: Option<&'a ProviderInfo>) -> Option<&'a str> {
    let failed = info.and_then(|info| match &info.status {
        ProviderStatus::Failed(why) | ProviderStatus::Unreachable(why) if info.enabled => {
            Some(why.as_str())
        }
        _ => None,
    });
    let unclear = (!form.has_a_likely_window()).then_some(UNCLEAR_CONTEXT);
    unclear.or(form.problem.as_deref()).or(failed)
}

fn buttons(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    form: &mut OwnForm,
    info: Option<&ProviderInfo>,
    enter: bool,
) -> bool {
    let mut leaves = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let saved = info.map(|info| OwnForm::of(info).draft(""));
        let draft = form.draft(&cx.state.settings.key);
        let changed = saved.is_none_or(|saved| saved != draft);
        let ready = form.is_ready() && changed && cx.store.online();
        let label = if info.is_some() { "Save" } else { "Add" };
        let save = widgets::Button::strong(label).enabled(ready).show(ui);
        if (save.clicked() || enter) && ready {
            form.waiting = true;
            form.problem = None;
            cx.act(Action::SaveOwnProvider(draft));
        }
        let Some(info) = info else {
            leaves = widgets::Button::quiet("Cancel").show(ui).clicked();
            if leaves {
                cx.state.settings.back();
            }
            return;
        };
        let test = widgets::Button::quiet("Test connection").enabled(!changed && info.enabled);
        if test.show(ui).clicked() {
            cx.act(Action::TestProvider(info.kind));
        }
        leaves = remove(ui, cx, info);
        if !leaves && problem(form, Some(info)).is_none() {
            ui.add_space(6.0);
            status(ui, cx, info);
        }
    });
    leaves
}

fn remove(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo) -> bool {
    let sure = Id::unique(("remove-provider", info.kind));
    let removing = ui.data(|data| data.get_temp(sure)).unwrap_or(false);
    if !removing {
        if widgets::Button::quiet("Remove").show(ui).clicked() {
            ui.data_mut(|data| data.insert_temp(sure, true));
        }
        return false;
    }
    let label = match info.key_hint {
        Some(_) => "Remove it and its key",
        None => "Remove it",
    };
    let removed = widgets::Button::danger(label).show(ui).clicked();
    let kept = widgets::Button::quiet("Keep it").show(ui).clicked();
    if removed || kept {
        ui.data_mut(|data| data.remove::<bool>(sure));
    }
    if removed {
        cx.act(Action::RemoveOwnProvider(info.kind));
        cx.state.settings.back();
    }
    removed
}

fn found(ui: &mut Ui, cx: &ViewContext<'_>, info: &ProviderInfo) {
    let models: Vec<&ModelInfo> = models_of(cx, info.kind).collect();
    if models.is_empty() {
        return;
    }
    ui.add_space(16.0);
    section(ui, "in the model picker");
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, model) in models.iter().enumerate() {
        let id = model.id.split_once('/').map_or("", |(_, id)| id);
        let id = if id == model.name { "" } else { id };
        model_row(ui, model, id, i + 1 == models.len());
    }
}
