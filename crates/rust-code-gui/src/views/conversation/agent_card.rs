use eframe::egui::{
    Align2, CursorIcon, Frame, Painter, Pos2, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2,
};

use common::{Block, Subagent, SubagentState};

use crate::state::{Action, PreviewKind};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::agents::{about, words};

const ROW: f32 = 56.0;
const INSET: f32 = 14.0;
const CHEVRON: f32 = 12.0;

pub(super) fn agent_cards(ui: &mut Ui, cx: &mut ViewContext<'_>, blocks: &[Block]) {
    let agents = blocks.iter().filter_map(|block| match block {
        Block::Agent(agent) => Some(agent),
        _ => None,
    });
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, agent) in agents.enumerate() {
                if i > 0 {
                    widgets::divider(ui, INSET);
                }
                row(ui, cx, agent);
            }
        });
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &Subagent) {
    let size = Vec2::new(ui.available_width(), ROW);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let label = format!("Agent {}, {}", agent.title, words(agent.state).long);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect.shrink(4.0), 9, color::surface());
        }
        paint(p, rect, cx, agent, resp.hovered());
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        cx.act(Action::OpenPreview(PreviewKind::Agent(agent.session)));
    }
}

fn paint(p: &Painter, rect: Rect, cx: &ViewContext<'_>, agent: &Subagent, hovered: bool) {
    let middle = rect.center().y;
    let chevron = Rect::from_center_size(
        pos2(rect.right() - INSET - CHEVRON / 2.0, middle),
        Vec2::splat(CHEVRON),
    );
    let tint = if hovered {
        color::text()
    } else {
        color::muted()
    };
    icons::paint(p, chevron, Icon::ChevronRight, tint);
    let right = status(p, cx, agent.state, pos2(chevron.left() - 10.0, middle));

    let left = rect.left() + INSET;
    let room = right - 12.0 - left;
    let line = |text: &str, font, tint, at: f32| {
        let text = widgets::truncated(p, text, font, tint, room);
        let top = middle + at - text.size().y / 2.0;
        p.galley(pos2(left, top), text, tint);
    };
    line(&agent.title, theme::medium(14.0), color::text(), -9.5);
    line(&about(agent), theme::sans(12.5), color::muted(), 10.5);
}

fn status(p: &Painter, cx: &ViewContext<'_>, now: SubagentState, end: Pos2) -> f32 {
    let words = words(now);
    let (text, tint) = (words.long, words.tint);
    let area = p.text(end, Align2::RIGHT_CENTER, text, theme::sans(12.5), tint);
    let mark = pos2(area.left() - 12.0, end.y);
    match now {
        SubagentState::Working => {
            widgets::spinner(p, mark, 5.0, cx.time, cx.state.reduce_motion);
        }
        SubagentState::Done | SubagentState::Failed => {
            let icon = if now == SubagentState::Done {
                Icon::Check
            } else {
                Icon::Close
            };
            let area = Rect::from_center_size(mark, Vec2::splat(13.0));
            icons::paint(p, area, icon, tint);
        }
        SubagentState::Queued | SubagentState::NeedsInput | SubagentState::Stopped => {
            return area.left();
        }
    }
    mark.x - 8.0
}
