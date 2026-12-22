use eframe::egui::{Align, Align2, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, TextField, submitted};
use crate::views::ViewContext;
use crate::views::settings::controls::{section, setting};
use crate::views::settings::providers::{hairline, is_set_up, models_of, note, set_enabled};

pub(super) fn detail(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo) {
    let kind = info.kind;
    if is_set_up(info) {
        setting(
            ui,
            &format!("Use {}", info.name),
            "Turn it off to hide its models from the model picker. What you set here stays saved.",
            60.0,
            |ui| {
                if widgets::toggle(ui, info.enabled, &info.name).clicked() {
                    set_enabled(cx, info, !info.enabled);
                }
            },
        );
    }
    ui.add_space(8.0);

    let enter = if info.needs_key {
        let key = key_section(ui, cx, info);
        ui.add_space(8.0);
        address_section(ui, cx, info) | key
    } else {
        let address = address_section(ui, cx, info);
        ui.add_space(8.0);
        address | (info.takes_key && key_section(ui, cx, info))
    };
    ui.add_space(12.0);
    actions(ui, cx, info, enter);

    let models: Vec<&ModelInfo> = models_of(cx, kind).collect();
    if !models.is_empty() {
        ui.add_space(16.0);
        section(ui, "models");
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, model) in models.iter().enumerate() {
            model_row(ui, model, i + 1 == models.len());
        }
    }
}

fn key_section(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo) -> bool {
    section(ui, "api key");
    let enter = key_field(ui, cx, info);
    if let Some(saved) = &info.key_hint {
        saved_key(ui, cx, info.kind, saved);
    } else if let Some(page) = &info.key_page {
        key_link(ui, page);
    }
    enter
}

fn address_section(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo) -> bool {
    section(
        ui,
        if info.needs_key {
            "endpoint"
        } else {
            "address"
        },
    );
    let resp = TextField::new("Address")
        .hint(&info.default_url)
        .font(theme::mono(13.0))
        .show(ui, &mut cx.state.settings.url);
    let about = if info.needs_key {
        "Only change this if you go through a proxy."
    } else {
        "If the model runs on another computer in your network, write the address of that computer. The app there has to let other computers connect."
    };
    note(ui, about);
    submitted(ui, &resp)
}

fn key_field(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo) -> bool {
    let settings = &mut cx.state.settings;
    let hint = match info.key_placeholder.as_str() {
        _ if info.key_hint.is_some() => "Paste a new key to replace the saved one",
        _ if !info.needs_key => "Only if you set one there",
        "" => "Paste your API key",
        prefix => prefix,
    };
    let shown = settings.show_key;
    let resp = TextField::new("API key")
        .hint(hint)
        .font(theme::mono(13.0))
        .password(!shown)
        .reserved(34.0)
        .show(ui, &mut settings.key);
    if std::mem::take(&mut settings.focus_key) {
        resp.request_focus();
    }
    let enter = submitted(ui, &resp);
    let (icon, label) = if shown {
        (Icon::EyeOff, "Hide key")
    } else {
        (Icon::Eye, "Show key")
    };
    let eye = Rect::from_center_size(
        resp.rect.right_center() + vec2(26.0, 0.0),
        Vec2::splat(30.0),
    );
    let eye = ui.new_child(UiBuilder::new().max_rect(eye)).add(
        IconButton::new(icon, label)
            .size(30.0, 16.0)
            .color(color::muted()),
    );
    if eye.clicked() {
        settings.show_key = !shown;
    }
    enter
}

fn saved_key(ui: &mut Ui, cx: &mut ViewContext<'_>, kind: ProviderKind, saved: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    let label = p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        "Saved as",
        theme::sans(12.5),
        color::muted(),
    );
    p.text(
        rect.left_center() + vec2(label.width() + 7.0, 0.0),
        Align2::LEFT_CENTER,
        saved,
        theme::mono(12.0),
        color::secondary(),
    );
    let mut end = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.with_max_x(rect.right() + 8.0))
            .layout(Layout::right_to_left(Align::Center)),
    );
    let font = theme::sans(12.5);
    if widgets::text_button(&mut end, "Remove key", font, color::red(), "Remove key").clicked() {
        cx.act(Action::ForgetProviderKey(kind));
    }
}

fn key_link(ui: &mut Ui, page: &str) {
    let shown = page.split("://").last().unwrap_or(page);
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.spacing_mut().item_spacing.x = 5.0;
        let font = theme::sans(12.5);
        let before = RichText::new("You can get a key at").font(font.clone());
        ui.label(before.color(color::muted()));
        let link = RichText::new(shown).font(font).color(color::accent_text());
        ui.hyperlink_to(link, page);
    });
}

fn actions(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo, enter: bool) {
    let kind = info.kind;
    let settings = &cx.state.settings;
    let key = settings.key.trim().to_owned();
    let url = match settings.url.trim() {
        "" => info.default_url.clone(),
        url => url.to_owned(),
    };
    let can_save = !key.is_empty() || url != info.base_url || !info.needs_key;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let save = if info.needs_key { "Save" } else { "Connect" };
        if widgets::Button::strong(save)
            .enabled(can_save)
            .show(ui)
            .clicked()
            || (enter && can_save)
        {
            cx.act(Action::UpdateProvider(ProviderUpdate {
                kind,
                enabled: true,
                api_key: (!key.is_empty()).then_some(key),
                base_url: url,
            }));
            cx.state.settings.key.clear();
            cx.state.settings.show_key = false;
        }
        if info.needs_key
            && widgets::Button::quiet("Test connection")
                .enabled(info.key_hint.is_some())
                .show(ui)
                .clicked()
        {
            cx.act(Action::TestProvider(kind));
        }
        ui.add_space(6.0);
        status(ui, cx, info);
    });
}

pub(super) fn status(ui: &mut Ui, cx: &ViewContext<'_>, info: &ProviderInfo) {
    let (text, tint) = match &info.status {
        _ if !info.enabled => return,
        ProviderStatus::NotConfigured => return,
        ProviderStatus::Checking => ("Checking…".to_owned(), color::secondary()),
        ProviderStatus::Connected { models: 1 } => {
            ("Connected, 1 model".to_owned(), color::secondary())
        }
        ProviderStatus::Connected { models } => {
            (format!("Connected, {models} models"), color::secondary())
        }
        ProviderStatus::Unreachable(why) => (why.clone(), color::yellow()),
        ProviderStatus::Failed(why) => (why.clone(), color::red()),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let p = ui.painter();
    let mut x = rect.left();
    let mark = pos2(x + 7.0, rect.center().y);
    match &info.status {
        ProviderStatus::Checking => {
            widgets::spinner(p, mark, 5.0, cx.time, cx.state.reduce_motion);
            x += 22.0;
        }
        ProviderStatus::Connected { .. } => {
            let area = Rect::from_center_size(mark, Vec2::splat(14.0));
            icons::paint(p, area, Icon::Check, tint);
            x += 22.0;
        }
        _ => {}
    }
    let line = widgets::truncated(p, &text, theme::sans(13.0), tint, rect.right() - x);
    p.galley(pos2(x, rect.center().y - line.size().y / 2.0), line, tint);
}

fn model_row(ui: &mut Ui, model: &ModelInfo, last: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    let room = (rect.width() - 16.0) / 2.0;
    let cut = |text: &str, font, tint| widgets::truncated(p, text, font, tint, room);
    let tint = if model.available {
        color::text()
    } else {
        color::muted()
    };
    let name = cut(&model.name, theme::sans(13.5), tint);
    let middle = rect.center().y;
    p.galley(pos2(rect.left(), middle - name.size().y / 2.0), name, tint);
    let id = cut(&model.id, theme::mono(12.0), color::muted());
    let at = pos2(rect.right() - id.size().x, middle - id.size().y / 2.0);
    p.galley(at, id, color::muted());
    if !last {
        hairline(p, rect);
    }
}
