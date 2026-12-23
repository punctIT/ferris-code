use eframe::egui::{
    Color32, CursorIcon, FontId, Painter, Pos2, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::color;
use crate::ui::widgets;
use crate::views::side_panels::details::value_colored;

pub(in crate::views) const HEIGHT: f32 = 54.0;
const INSET: f32 = 8.0;
const MARK: f32 = 14.0;

pub(in crate::views) enum Clicked {
    Open,
    Stop,
}

pub(in crate::views) struct Entry<'a> {
    pub(in crate::views) title: (&'a str, FontId),
    pub(in crate::views) detail: Option<(&'a str, FontId)>,
    pub(in crate::views) status: (&'a str, Color32),
    pub(in crate::views) can_stop: bool,
    pub(in crate::views) hint: &'static str,
}

impl Entry<'_> {
    pub(in crate::views) fn show(
        self,
        ui: &mut Ui,
        mark: impl FnOnce(&Painter, Pos2),
    ) -> Option<Clicked> {
        let size = Vec2::new(ui.available_width(), HEIGHT);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let (title, title_font) = self.title;
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
        let first = rect.top() + 18.0;
        let stop_at = pos2(rect.right() - INSET - 12.0, first);
        let stop_area = Rect::from_center_size(stop_at, Vec2::splat(24.0));
        let stop = self.can_stop.then(|| {
            let stop = ui.interact(stop_area, resp.id.with("stop"), Sense::click());
            stop.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Stop"));
            stop
        });
        let over_stop = stop.as_ref().is_some_and(|stop| stop.hovered());
        let hovered = resp.hovered() || over_stop;

        let p = ui.painter();
        if hovered {
            p.rect_filled(rect, 8, color::surface());
        }
        mark(p, pos2(rect.left() + INSET + MARK / 2.0, first));
        let right = if self.can_stop && hovered {
            stop_button(p, stop_area, over_stop);
            stop_area.left()
        } else {
            let (status, tint) = self.status;
            value_colored(p, rect.right() - INSET, first, status, tint)
        };
        let left = rect.left() + INSET + MARK + 10.0;
        let line = |text: &str, font, tint, middle: f32, right: f32| {
            let text = widgets::truncated(p, text, font, tint, right - left);
            p.galley(pos2(left, middle - text.size().y / 2.0), text, tint);
        };
        line(title, title_font, color::text(), first, right - 10.0);
        if let Some((detail, font)) = self.detail {
            let second = rect.top() + 38.0;
            line(detail, font, color::muted(), second, rect.right() - INSET);
        }

        if stop.is_some_and(|stop| stop.on_hover_text("Stop").clicked()) {
            return Some(Clicked::Stop);
        }
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        let opened = resp.on_hover_text(self.hint).clicked();
        opened.then_some(Clicked::Open)
    }
}

fn stop_button(p: &Painter, area: Rect, hovered: bool) {
    let tint = if hovered {
        p.rect_filled(area, 6, color::selected());
        color::red()
    } else {
        color::secondary()
    };
    icons::paint(p, area.shrink(5.0), Icon::Stop, tint);
}
