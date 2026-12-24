use eframe::egui::{Align2, Color32, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};

pub(in crate::views::side_panels) const HEADER: f32 = 44.0;
const BUTTON: f32 = 26.0;

pub(in crate::views::side_panels) fn header(
    ui: &mut Ui,
    icon: Option<Icon>,
    title: &str,
    right: impl FnOnce(&mut Ui, Rect) -> f32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let right_start = right(ui, rect);
    let p = ui.painter();
    let mut x = rect.left() + 14.0;
    if let Some(icon) = icon {
        let area =
            Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(16.0));
        icons::paint(p, area, icon, color::muted());
        x = area.right() + 10.0;
    }
    let g = widgets::truncated(
        p,
        title,
        theme::mono(12.5),
        color::text(),
        right_start - 12.0 - x,
    );
    p.galley(
        pos2(x, rect.center().y - g.size().y / 2.0),
        g,
        color::text(),
    );
    let line = Stroke::new(1.0, color::border());
    p.hline(rect.x_range(), rect.bottom() - 0.5, line);
}

pub(in crate::views::side_panels) fn right_text(
    ui: &Ui,
    right: f32,
    cy: f32,
    text: &str,
    fg: Color32,
) -> f32 {
    ui.painter()
        .text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            text,
            theme::mono(12.5),
            fg,
        )
        .left()
}

pub(in crate::views::side_panels::preview) struct Buttons {
    pub(in crate::views::side_panels::preview) right: f32,
    pub(in crate::views::side_panels::preview) middle: f32,
}

impl Buttons {
    pub(in crate::views::side_panels::preview) fn of(header: Rect) -> Self {
        Self {
            right: header.right() - 8.0,
            middle: header.center().y,
        }
    }

    pub(in crate::views::side_panels::preview) fn button(
        &mut self,
        ui: &mut Ui,
        icon: Icon,
        label: &'static str,
    ) -> bool {
        self.lit(ui, icon, label, false)
    }

    pub(in crate::views::side_panels::preview) fn lit(
        &mut self,
        ui: &mut Ui,
        icon: Icon,
        label: &'static str,
        is_on: bool,
    ) -> bool {
        let center = pos2(self.right - BUTTON / 2.0, self.middle);
        let area = Rect::from_center_size(center, Vec2::splat(BUTTON));
        self.right = area.left() - 2.0;
        let button = IconButton::new(icon, label)
            .size(BUTTON, 14.0)
            .active(is_on);
        ui.put(area, button).clicked()
    }
}
