use eframe::egui::{
    CursorIcon, Id, Popup, Pos2, Rect, Response, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
};

use common::{Activity, SessionKind, SessionSummary};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::shared::menus::session_menu;

const HEIGHT: f32 = 38.0;
const DOTS: f32 = 26.0;

pub fn session_row(ui: &mut Ui, cx: &mut ViewContext<'_>, session: &SessionSummary, on: bool) {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, row) = ui.allocate_exact_size(size, Sense::click());
    row.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &session.title));
    if ui.is_rect_visible(rect) {
        let menu = ui.scope_id().with("options");
        let lively = on || row.contains_pointer() || Popup::is_id_open(ui.ctx(), menu);
        if lively {
            ui.painter().rect_filled(rect, 8, color::surface());
        }
        let left = mark(ui, rect, session, on);
        let right = if lively {
            options(ui, menu, cx, rect, session)
        } else {
            status(ui, cx, rect, session.activity)
        };
        let tint = if on { color::text() } else { color::text_row() };
        let p = ui.painter();
        let font = theme::sans(14.0);
        let title = widgets::truncated(p, &session.title, font, tint, right - left);
        let top = rect.center().y - title.size().y / 2.0;
        p.galley(pos2(left, top), title, tint);
    }
    session_menu::on_right_click(&row, cx, session);
    if hinted(row, session, on).clicked() {
        cx.act(Action::OpenSession(session.id));
    }
}

fn hinted(row: Response, session: &SessionSummary, on: bool) -> Response {
    let row = row.on_hover_cursor(CursorIcon::PointingHand);
    if session.activity == Activity::NeedsInput && !on {
        row.on_hover_text("Needs your input")
    } else {
        row
    }
}

fn mark(ui: &Ui, rect: Rect, session: &SessionSummary, on: bool) -> f32 {
    let p = ui.painter();
    if on {
        let bar = Rect::from_min_max(
            pos2(rect.left() + 4.0, rect.top() + 11.0),
            pos2(rect.left() + 7.0, rect.bottom() - 11.0),
        );
        p.rect_filled(bar, 2, color::accent());
    }
    let left = rect.left() + 14.0;
    if !session.pinned {
        return left;
    }
    let icon = match session.kind {
        SessionKind::Code => Icon::Code,
        SessionKind::Chat => Icon::Chat,
    };
    let area = Rect::from_center_size(pos2(left + 7.5, rect.center().y), Vec2::splat(15.0));
    icons::paint(p, area, icon, color::secondary());
    area.right() + 10.0
}

fn options(
    ui: &mut Ui,
    menu: Id,
    cx: &mut ViewContext<'_>,
    rect: Rect,
    session: &SessionSummary,
) -> f32 {
    let center = pos2(rect.right() - 4.0 - DOTS / 2.0, rect.center().y);
    let area = Rect::from_center_size(center, Vec2::splat(DOTS));
    let mut spot = ui.new_child(UiBuilder::new().max_rect(area));
    let dots = spot.add(IconButton::new(Icon::Dots, "Session options").size(DOTS, 16.0));
    session_menu::on_click(&dots, menu, cx, session);
    area.left() - 6.0
}

fn status(ui: &Ui, cx: &ViewContext<'_>, rect: Rect, activity: Activity) -> f32 {
    let p = ui.painter();
    let right = rect.right() - 8.0;
    let at = |inset: f32| Pos2::new(right - inset, rect.center().y);
    if activity == Activity::NeedsInput {
        p.circle_filled(at(4.0), 3.5, color::yellow());
        right - 17.0
    } else if activity.is_busy() {
        widgets::pulse(p, at(6.0), cx.time, cx.state.reduce_motion);
        right - 22.0
    } else {
        right
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput, vec2};

    use common::SessionId;

    use super::*;
    use crate::state::UiState;
    use crate::state::store::Store;

    struct Play {
        ctx: Context,
        store: Store,
        state: UiState,
        time: f64,
    }

    impl Play {
        fn new() -> Self {
            let ctx = Context::default();
            theme::install(&ctx);
            Self {
                ctx,
                store: Store::default(),
                state: UiState::default(),
                time: 0.0,
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> Vec<Action> {
            self.time += 0.1;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let session = SessionSummary {
                id: SessionId(1),
                kind: SessionKind::Code,
                title: "Make the header sticky".into(),
                pinned: false,
                activity: Activity::Idle,
                workspace: None,
                parent: None,
                aside: false,
                choice: None,
            };
            let mut actions = Vec::new();
            let ctx = self.ctx.clone();
            let mut out = ctx.run_ui(input, |ui| {
                let mut cx = ViewContext {
                    store: &self.store,
                    state: &mut self.state,
                    actions: &mut actions,
                    time: self.time,
                };
                ui.set_max_width(280.0);
                session_row(ui, &mut cx, &session, false);
            });
            out.textures_delta.clear();
            actions
        }

        fn point(&mut self, at: Pos2) {
            for _ in 0..3 {
                self.frame(vec![Event::PointerMoved(at)]);
            }
        }

        fn click(&mut self, at: Pos2, button: PointerButton) -> Vec<Action> {
            self.point(at);
            let press = |pressed| Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let mut actions = self.frame(vec![press(true)]);
            actions.extend(self.frame(vec![press(false)]));
            actions
        }
    }

    #[test]
    fn the_menu_stays_open_while_the_pointer_is_on_it() {
        for (at, button) in [
            (pos2(263.0, 19.0), PointerButton::Primary),
            (pos2(120.0, 19.0), PointerButton::Secondary),
        ] {
            let mut play = Play::new();
            play.click(at, button);
            assert!(Popup::is_any_open(&play.ctx));
            let below = pos2(at.x + 40.0, 160.0);
            play.point(below);
            assert!(Popup::is_any_open(&play.ctx));
            let first = pos2(at.x + 40.0, at.y + 32.0);
            let actions = play.click(first, PointerButton::Primary);
            assert!(matches!(actions[..], [Action::AskToRename(SessionId(1))]));
            play.frame(vec![]);
            assert!(!Popup::is_any_open(&play.ctx));
        }
    }
}
