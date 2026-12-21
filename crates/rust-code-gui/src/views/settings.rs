//! Fereastra de setări (deschisă din Settings, din meniu sau cu Ctrl+,).

use eframe::egui::{self, Align, Id, Layout, Margin, Modal, RichText, Stroke, Ui};

use common::ProviderKind;

use super::{Ctx, popup_frame};
use crate::icons::Icon;
use crate::state::Action;
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

pub fn show(ctx: &egui::Context, cx: &mut Ctx<'_>) {
    if !cx.state.settings_open {
        return;
    }
    let modal = Modal::new(Id::unique("settings"))
        .frame(popup_frame().inner_margin(Margin::same(20)))
        .backdrop_color(egui::Color32::from_black_alpha(140))
        .show(ctx, |ui| {
            ui.set_width(460.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            controls_visuals(ui);
            let mut close = false;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Settings")
                        .font(theme::medium(20.0))
                        .color(color::TEXT),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui
                        .add(IconButton::new(Icon::Close, "Close").size(32.0, 16.0))
                        .clicked();
                });
            });
            ui.add_space(6.0);

            section(ui, "Appearance");
            ui.checkbox(&mut cx.state.reduce_motion, "Reduce motion")
                .on_hover_text("Ferris stands still and spinners stop.");
            ui.add_space(8.0);

            section(ui, "Default model");
            let models: Vec<_> = cx.store.models.iter().filter(|m| m.available).collect();
            for m in models {
                let selected = cx.state.composer.model == m.id;
                if ui
                    .radio(selected, RichText::new(&m.name).font(theme::sans(14.0)))
                    .clicked()
                {
                    cx.act(Action::SelectModel(m.id.clone()));
                }
            }
            ui.add_space(8.0);

            section(ui, "API keys");
            for provider in [
                ProviderKind::Anthropic,
                ProviderKind::Google,
                ProviderKind::Local,
            ] {
                let status = match provider {
                    ProviderKind::Local => "Not running",
                    _ => "Connected (mock)",
                };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(provider.label())
                            .font(theme::mono(13.0))
                            .color(color::TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(status)
                                .font(theme::sans(13.0))
                                .color(color::MUTED),
                        );
                    });
                });
            }
            ui.label(
                RichText::new(
                    "Keys will be stored by the service. For now these are placeholders.",
                )
                .font(theme::sans(12.5))
                .color(color::NOTE),
            );
            ui.add_space(8.0);

            widgets::divider(ui, 0.0);
            ui.label(
                RichText::new(concat!("rust-code v", env!("CARGO_PKG_VERSION"), " · egui"))
                    .font(theme::mono(12.0))
                    .color(color::MUTED),
            );
            close
        });
    if modal.inner || modal.should_close() {
        cx.state.settings_open = false;
    }
}

/// Căsuțele și butoanele radio au nevoie de contur, altfel se pierd pe fundalul ferestrei.
fn controls_visuals(ui: &mut Ui) {
    let v = ui.visuals_mut();
    for (w, stroke) in [
        (&mut v.widgets.inactive, color::INPUT_BORDER),
        (&mut v.widgets.hovered, color::MUTED),
        (&mut v.widgets.active, color::SECONDARY),
    ] {
        w.bg_fill = color::SELECTED;
        w.bg_stroke = Stroke::new(1.0, stroke);
        w.fg_stroke = Stroke::new(1.5, color::TEXT);
    }
}

fn section(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .font(theme::mono(12.0))
            .color(color::MUTED),
    );
}
