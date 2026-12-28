use eframe::egui::{self, Align, Frame, Label, Layout, Margin, ScrollArea, Stroke, Ui, WidgetText};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::text::{selection, syntax};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

pub fn code_block(ui: &mut Ui, cx: &mut ViewContext<'_>, lang: &str, code: &str) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new()
                .inner_margin(Margin {
                    left: 14,
                    right: 6,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = if lang.is_empty() { "text" } else { lang };
                        let label = egui::RichText::new(label).font(theme::mono(12.0));
                        ui.add(Label::new(label.color(color::muted())).selectable(false));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(IconButton::new(Icon::Copy, "Copy code").size(30.0, 15.0))
                                .clicked()
                            {
                                cx.act(Action::Copy(code.to_owned()));
                            }
                        });
                    });
                });
            widgets::divider(ui, 0.0);
            Frame::new()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ScrollArea::horizontal()
                        .id_salt("code")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let job = syntax::highlight(code, lang, 13.0, 1.65);
                            selection::label(ui, Label::new(WidgetText::from(job)).extend());
                        });
                });
        });
}
