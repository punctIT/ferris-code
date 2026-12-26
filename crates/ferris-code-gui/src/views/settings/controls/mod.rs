pub(super) mod keys;

use eframe::egui::{
    Align, CursorIcon, Label, Layout, Painter, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};

pub(super) fn section(ui: &mut Ui, title: &str) -> Rect {
    ui.add_space(10.0);
    let title = RichText::new(title).font(theme::mono(12.0));
    let title = ui.label(title.color(color::muted())).rect;
    ui.add_space(2.0);
    title
}

pub(super) fn setting(
    ui: &mut Ui,
    title: &str,
    desc: &str,
    control_w: f32,
    control: impl FnOnce(&mut Ui),
) {
    ui.add_space(12.0);
    let width = ui.available_width();
    let text = ui
        .scope(|ui| {
            ui.set_max_width(width - control_w - 28.0);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new(title)
                    .font(theme::sans(14.5))
                    .color(color::text()),
            );
            ui.add(
                Label::new(
                    RichText::new(desc)
                        .font(theme::sans(12.5))
                        .color(color::muted()),
                )
                .wrap(),
            );
        })
        .response
        .rect;
    let left = text.left();
    let area = Rect::from_min_max(
        pos2(left + width - control_w, text.top()),
        pos2(left + width, text.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(area)
            .layout(Layout::right_to_left(Align::Center)),
        control,
    );
    ui.add_space(12.0);
    widgets::divider(ui, 0.0);
}

pub(super) fn select_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    let p = ui.painter();
    p.rect_filled(
        rect,
        9,
        if resp.hovered() {
            color::selected()
        } else {
            color::sidebar()
        },
    );
    p.rect_stroke(
        rect,
        9,
        Stroke::new(1.0, color::border()),
        StrokeKind::Inside,
    );
    let g = widgets::truncated(p, text, theme::sans(13.5), color::text(), width - 44.0);
    p.galley(
        pos2(rect.left() + 12.0, rect.center().y - g.size().y / 2.0),
        g,
        color::text(),
    );
    icons::paint(
        p,
        Rect::from_center_size(
            pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(13.0),
        ),
        Icon::ChevronDown,
        color::muted(),
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub(super) fn hairline(p: &Painter, row: Rect) {
    p.hline(
        row.x_range(),
        row.bottom(),
        Stroke::new(1.0, color::border()),
    );
}

pub(super) fn problem(ui: &mut Ui, told: Option<&str>) {
    if let Some(told) = told {
        let told = RichText::new(told).font(theme::sans(12.5));
        ui.add_space(6.0);
        ui.add(Label::new(told.color(color::red())).wrap());
    }
}

pub(super) fn note(ui: &mut Ui, text: &str) {
    let text = RichText::new(text).font(theme::sans(12.5));
    ui.add(Label::new(text.color(color::muted())).wrap());
}
