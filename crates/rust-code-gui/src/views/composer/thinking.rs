use std::time::Duration;

use eframe::egui::{
    Color32, CursorIcon, Id, Rect, Response, Role, Sense, Tooltip, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::Thinking;

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;

const HEIGHT: f32 = 30.0;
const ICON: f32 = 17.0;
const LIT: f32 = 0.16;
const AFTER_TEXT: f32 = 10.0;
const EXPLAINED: f64 = 3.0;

pub(super) struct Bulb {
    pub grows: f32,
    on: bool,
    thinking: Thinking,
}

impl Bulb {
    pub(super) const WIDTH: f32 = 30.0;

    pub(super) fn of(ui: &Ui, cx: &ViewContext<'_>) -> Option<Self> {
        let model = cx.store.model(&cx.state.composer.model)?;
        if model.thinking == Thinking::Never {
            return None;
        }
        let width = |on: bool| {
            let text = word(model.thinking, on).to_owned();
            let font = theme::mono(12.5);
            let text = ui
                .painter()
                .layout_no_wrap(text, font, Color32::PLACEHOLDER);
            text.size().x
        };
        let fixed = model.thinking == Thinking::Always;
        Some(Self {
            grows: (width(true).max(width(false)) + AFTER_TEXT).ceil(),
            on: fixed || !cx.state.composer.without_thinking,
            thinking: model.thinking,
        })
    }

    pub(super) fn grown(&self, ui: &Ui, cx: &ViewContext<'_>) -> f32 {
        let ctx = ui.ctx();
        let seen = ctx.read_response(Self::id());
        let open = seen.is_some_and(|bulb| bulb.contains_pointer() || bulb.has_focus());
        let id = Self::id().with("open");
        (self.grows * motion::openness(ctx, id, open, cx.state.reduce_motion)).round()
    }

    pub(super) fn show(&self, ui: &mut Ui, cx: &mut ViewContext<'_>, grown: f32) {
        let size = vec2(Self::WIDTH + grown, HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let bulb = ui.interact(rect, Self::id(), Sense::click());
        let fixed = self.thinking == Thinking::Always;
        bulb.widget_info(|| WidgetInfo::selected(Role::CheckBox, !fixed, self.on, "Thinking"));
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, grown, bulb.hovered());
        }
        let bulb = bulb.on_hover_cursor(CursorIcon::PointingHand);
        if !fixed && bulb.clicked() {
            cx.act(Action::SetThinking(!self.on));
        }
        self.explain(&bulb, fixed, cx.time);
    }

    fn explain(&self, bulb: &Response, fixed: bool, now: f64) {
        let explained = match (self.thinking, self.on) {
            (Thinking::Optional, true) => "Thinks before it answers. Click to turn it off",
            (Thinking::Optional, false) => "Answers right away. Click to let it think first",
            (Thinking::Reducible, true) => "Thinks before it answers. Click to make it think less",
            (Thinking::Reducible, false) => "Thinks only a little. Click to let it think more",
            _ => "This model always thinks before it answers. It can't be turned off",
        };
        let ctx = &bulb.ctx;
        let asked = Self::id().with("asked");
        if fixed && bulb.clicked() {
            ctx.data_mut(|data| data.insert_temp(asked, now));
        }
        let since = ctx.data(|data| data.get_temp::<f64>(asked));
        let left = since.map_or(0.0, |since| since + EXPLAINED - now);
        if fixed && left > 0.0 {
            Tooltip::always_open(ctx.clone(), bulb.layer_id, bulb.id, bulb).show(|ui| {
                ui.label(explained);
            });
            ctx.request_repaint_after(Duration::from_secs_f64(left));
        } else {
            bulb.clone().on_hover_text(explained);
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect, grown: f32, hovered: bool) {
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        if self.on {
            p.rect_filled(rect, 8, color::accent().gamma_multiply(LIT));
        } else if hovered {
            p.rect_filled(rect, 8, color::selected());
        }
        let (icon, tint) = match (self.on, hovered) {
            (true, _) => (Icon::ThoughtLit, color::accent_text()),
            (false, true) => (Icon::Thought, color::text()),
            (false, false) => (Icon::Thought, color::muted()),
        };
        let middle = rect.center().y;
        let at = pos2(rect.left() + Self::WIDTH / 2.0, middle);
        icons::paint(
            &p,
            Rect::from_center_size(at, Vec2::splat(ICON)),
            icon,
            tint,
        );
        if grown > 0.0 {
            let tint = tint.gamma_multiply(grown / self.grows);
            let text = word(self.thinking, self.on).to_owned();
            let text = p.layout_no_wrap(text, theme::mono(12.5), tint);
            let top = middle - text.size().y / 2.0;
            p.galley(pos2(rect.left() + Self::WIDTH, top), text, tint);
        }
    }

    fn id() -> Id {
        Id::unique("composer-thinking")
    }
}

fn word(thinking: Thinking, on: bool) -> &'static str {
    match (thinking, on) {
        (Thinking::Optional, false) => "thinking off",
        (Thinking::Reducible, false) => "thinking less",
        (Thinking::Always, _) => "always thinks",
        _ => "thinking on",
    }
}
