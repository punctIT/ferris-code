use std::time::Duration;

use eframe::egui::{
    Color32, CursorIcon, Id, Painter, Popup, Rect, RectAlign, Response, Role, Sense, Tooltip, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

use common::{Effort, Thinking};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

const WORD: &str = "thinking";
const HEIGHT: f32 = 30.0;
const ICON: f32 = 17.0;
const LIT: f32 = 0.16;
const AFTER_TEXT: f32 = 10.0;
const EXPLAINED: f64 = 3.0;
const MENU: f32 = 190.0;
const STEP: Vec2 = vec2(3.0, 1.8);
const BETWEEN_STEPS: f32 = 1.2;
const STEPS_FROM_END: f32 = 5.5;
const MAKES_ROOM: f32 = 3.0;
const NOT_REACHED: f32 = 0.3;

pub(super) struct Bulb {
    pub grows: f32,
    on: bool,
    thinking: Thinking,
    efforts: Vec<Effort>,
    effort: Option<Effort>,
}

impl Bulb {
    pub(super) const WIDTH: f32 = 30.0;

    pub(super) fn of(ui: &Ui, cx: &ViewContext<'_>) -> Option<Self> {
        let choice = cx.choice();
        let model = cx.store.model(&choice.model)?;
        if model.thinking == Thinking::Never {
            return None;
        }
        let font = theme::mono(12.5);
        let word = ui
            .painter()
            .layout_no_wrap(WORD.into(), font, Color32::PLACEHOLDER);
        Some(Self {
            grows: (word.size().x + AFTER_TEXT).ceil(),
            on: model.thinking == Thinking::Always || choice.thinking,
            thinking: model.thinking,
            efforts: model.efforts.clone(),
            effort: choice.effort_of(model.thinking, &model.efforts),
        })
    }

    fn has_levels(&self) -> bool {
        !self.efforts.is_empty()
    }

    fn is_fixed(&self) -> bool {
        self.thinking == Thinking::Always && !self.has_levels()
    }

    pub(super) fn grown(&self, ui: &Ui, cx: &ViewContext<'_>) -> f32 {
        let ctx = ui.ctx();
        let seen = ctx.read_response(Self::id());
        let open = seen.is_some_and(|bulb| bulb.contains_pointer() || bulb.has_focus())
            || Popup::is_id_open(ctx, Self::menu());
        let id = Self::id().with("open");
        (self.grows * motion::openness(ctx, id, open, cx.state.reduce_motion)).round()
    }

    pub(super) fn show(&self, ui: &mut Ui, cx: &mut ViewContext<'_>, place: RectAlign, grown: f32) {
        let size = vec2(Self::WIDTH + grown, HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let bulb = ui.interact(rect, Self::id(), Sense::click());
        bulb.widget_info(|| {
            if self.has_levels() {
                WidgetInfo::labeled(Role::Button, true, "Thinking")
            } else {
                WidgetInfo::selected(Role::CheckBox, !self.is_fixed(), self.on, "Thinking")
            }
        });
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, grown, bulb.hovered());
        }
        let bulb = bulb.on_hover_cursor(CursorIcon::PointingHand);
        if self.has_levels() {
            let open = Popup::is_id_open(ui.ctx(), Self::menu());
            widgets::dropdown(&bulb, Self::menu(), place, MENU, |ui| self.levels(ui, cx));
            if !open {
                bulb.on_hover_text("How much it thinks before it answers. Click to choose");
            }
            return;
        }
        if !self.is_fixed() && bulb.clicked() {
            cx.act(Action::SetThinking(!self.on));
        }
        self.explain(&bulb, cx.time);
    }

    fn levels(&self, ui: &mut Ui, cx: &mut ViewContext<'_>) {
        widgets::menu_label(ui, "effort");
        let mut choose = |ui: &mut Ui, name: &str, chosen: bool, action: Action| {
            if MenuRow::new(name).selected(chosen).show(ui).clicked() {
                cx.act(action);
                ui.close();
            }
        };
        if self.thinking == Thinking::Optional {
            choose(ui, "Off", !self.on, Action::SetThinking(false));
        }
        let is_auto = self.on && self.effort.is_none();
        choose(ui, "Auto", is_auto, Action::SetEffort(None));
        for effort in &self.efforts {
            let chosen = self.effort == Some(*effort);
            let action = Action::SetEffort(Some(*effort));
            choose(ui, effort.label(), chosen, action);
        }
    }

    fn explain(&self, bulb: &Response, now: f64) {
        let fixed = self.is_fixed();
        let explained = match (fixed, self.on) {
            (true, _) => "This model always thinks before it answers. It can't be turned off",
            (false, true) => "Thinks before it answers. Click to turn it off",
            (false, false) => "Answers right away. Click to let it think first",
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
        let mut at = pos2(rect.left() + Self::WIDTH / 2.0, middle);
        if self.has_levels() {
            self.paint_steps(&p, rect, tint);
            at.x -= MAKES_ROOM;
        }
        let area = Rect::from_center_size(at, Vec2::splat(ICON));
        icons::paint(&p, area, icon, tint);
        if grown > 0.0 {
            let tint = tint.gamma_multiply(grown / self.grows);
            let text = p.layout_no_wrap(WORD.into(), theme::mono(12.5), tint);
            let top = middle - text.size().y / 2.0;
            p.galley(pos2(rect.left() + Self::WIDTH, top), text, tint);
        }
    }

    fn paint_steps(&self, p: &Painter, rect: Rect, tint: Color32) {
        let count = self.efforts.len() as f32;
        let tall = count * STEP.y + (count - 1.0) * BETWEEN_STEPS;
        let x = rect.left() + Self::WIDTH - STEPS_FROM_END;
        let mut bottom = rect.center().y + tall / 2.0;
        for effort in &self.efforts {
            let reached = self.effort.is_some_and(|chosen| *effort <= chosen);
            let tint = if reached {
                tint
            } else {
                tint.gamma_multiply(NOT_REACHED)
            };
            let center = pos2(x, bottom - STEP.y / 2.0);
            p.rect_filled(Rect::from_center_size(center, STEP), 0.8, tint);
            bottom -= STEP.y + BETWEEN_STEPS;
        }
    }

    fn id() -> Id {
        Id::unique("composer-thinking")
    }

    fn menu() -> Id {
        Self::id().with("menu")
    }
}
