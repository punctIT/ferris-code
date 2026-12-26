mod new_version;

use eframe::egui::{Align2, Label, RichText, Sense, Stroke, Ui, pos2, vec2};

use crate::mascot::{Mascot, MascotState};
use crate::state::store::Link;
use crate::ui::text::syntax;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        ui.add(Mascot::new(MascotState::Idle).size(140.0));
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(
                RichText::new("ferris-code")
                    .font(theme::medium(26.0))
                    .color(color::text()),
            );
            ui.label(
                RichText::new(concat!("version ", env!("CARGO_PKG_VERSION")))
                    .font(theme::mono(12.5))
                    .color(color::muted()),
            );
        });
    });
    ui.add_space(14.0);
    ui.add(
        Label::new(
            RichText::new(
                "A desktop coding agent for projects in any language, with several model providers. The app itself is written in Rust.",
            )
            .font(theme::sans(14.0))
            .color(color::secondary()),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    new_version::show(ui, cx);
    ui.add_space(10.0);
    let languages = format!("syntect · {} languages", syntax::language_count());
    let service = match (cx.store.link, &cx.store.service) {
        (Link::Online, Some(s)) => format!("Connected · {} · {}", s.version, s.about),
        (Link::Incompatible, _) => "Needs an update".to_owned(),
        _ => "Unavailable, retrying…".to_owned(),
    };
    let rows = [
        ("Interface", "egui 0.38 · wgpu"),
        ("Syntax highlighting", languages.as_str()),
        ("Service", service.as_str()),
        (
            "License",
            option_env!("CARGO_PKG_LICENSE").unwrap_or("not set"),
        ),
    ];
    for (name, value) in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
        let p = ui.painter();
        p.text(
            pos2(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            name,
            theme::sans(13.5),
            color::muted(),
        );
        p.text(
            pos2(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            value,
            theme::mono(12.5),
            color::text(),
        );
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, color::divider()),
        );
    }
}
