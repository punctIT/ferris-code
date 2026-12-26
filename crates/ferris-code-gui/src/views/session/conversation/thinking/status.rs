use std::time::Duration;

use eframe::egui::{
    CornerRadius, CursorIcon, Frame, Id, Margin, Rect, RichText, Role, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::{Activity, Block, ToolKind, ToolStatus};

use crate::mascot::{Mascot, MascotState};
use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::thinking::busy_words::{THINKING, busy_words};
use crate::views::session::conversation::thinking::steps::{has_steps, steps};

const HEIGHT: f32 = 32.0;
const SIDE: f32 = 12.0;
const TALLEST: f32 = 240.0;
const LONGEST_COMMAND: usize = 48;

pub fn status_line(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let answer = open.messages.last().map(|message| &message.blocks[..]);
    let blocks = answer.filter(|blocks| has_steps(blocks));
    let id = Id::unique(("what it does", open.summary.id.0));
    let is_shown = cx.state.shown_thinking.contains(&open.summary.id);
    let is_open = is_shown && blocks.is_some();
    let openness = motion::unfolded(ui.ctx(), id, is_open, cx.state.reduce_motion);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            ui.set_min_height(40.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            mark(ui, cx, open);
            if words(ui, cx, open, blocks.is_some().then_some(openness)) {
                cx.act(Action::ToggleThinking(open.summary.id));
            }
            if open.summary.parent.is_none() {
                let hint = RichText::new("esc to interrupt").font(theme::mono(12.5));
                ui.label(hint.color(color::muted()));
            }
        });
        if let Some(blocks) = blocks {
            widgets::fold(ui, id.with("steps"), openness, |ui| menu(ui, blocks));
        }
    });
    ui.ctx().request_repaint_after(Duration::from_millis(500));
}

fn mark(ui: &mut Ui, cx: &ViewContext<'_>, open: &OpenSession) {
    if cx.state.prefs.show_mascot && open.summary.parent.is_none() {
        ui.add(Mascot::new(MascotState::from(open.summary.activity)).size(60.0));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 30.0), Sense::hover());
    let still = cx.state.reduce_motion;
    widgets::pulse(ui.painter(), rect.center(), cx.time, still);
}

fn words(ui: &mut Ui, cx: &ViewContext<'_>, open: &OpenSession, openness: Option<f32>) -> bool {
    let secs = open.busy_since.map_or(0, |s| (cx.time - s).max(0.0) as u64);
    let p = ui.painter();
    let doing = p.layout_no_wrap(doing(cx, open), theme::medium(14.0), color::accent_text());
    let time = p.layout_no_wrap(elapsed(secs), theme::mono(12.5), color::muted());
    let arrow = openness.map_or(0.0, |_| 20.0);
    let width = SIDE + doing.size().x + 10.0 + time.size().x + arrow + SIDE;
    let sense = openness.map_or(Sense::hover(), |_| Sense::click());
    let (rect, mut pill) = ui.allocate_exact_size(vec2(width, HEIGHT), sense);
    if let Some(openness) = openness {
        pill.widget_info(|| {
            WidgetInfo::selected(Role::Button, true, openness > 0.5, "What it is doing")
        });
        let round = CornerRadius::same(10);
        if pill.hovered() {
            ui.painter().rect_filled(rect, round, color::surface());
        }
        let line = Stroke::new(1.0, color::border().gamma_multiply(openness));
        ui.painter()
            .rect_stroke(rect, round, line, StrokeKind::Inside);
        let icon = if openness > 0.5 {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let center = pos2(rect.right() - SIDE - 6.0, rect.center().y);
        let area = Rect::from_center_size(center, Vec2::splat(12.0));
        icons::paint(ui.painter(), area, icon, color::muted());
        pill = pill.on_hover_cursor(CursorIcon::PointingHand);
    }
    let mut left = rect.left() + SIDE;
    for text in [doing, time] {
        let size = text.size();
        let place = pos2(left, rect.center().y - size.y / 2.0);
        ui.painter().galley(place, text, color::muted());
        left += size.x + 10.0;
    }
    pill.clicked()
}

fn menu(ui: &mut Ui, blocks: &[Block]) {
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical()
                .max_height(TALLEST)
                .auto_shrink([false, true])
                .stick_to_bottom(true)
                .show(ui, |ui| steps(ui, blocks));
        });
}

fn doing(cx: &ViewContext<'_>, open: &OpenSession) -> String {
    match open.summary.activity {
        Activity::Offline => return "No connection to the model. Trying again…".into(),
        Activity::NeedsInput => return "Waiting for your answer".into(),
        Activity::Queued => return "Waiting for its turn".into(),
        Activity::Asleep => return awaited(open),
        Activity::Working => {
            if let Some(agents) = agents_at_work(open) {
                return agents;
            }
        }
        _ => {}
    }
    match open.seconds_to_wait(cx.time) {
        Some(0) => "Continuing…".into(),
        Some(secs) => format!("Limit reached, continuing in {}", elapsed(secs.into())),
        None if draws(cx, open) => "Drawing…".into(),
        None if cx.state.reduce_motion => THINKING.into(),
        None => {
            let secs = open.busy_since.map_or(0.0, |since| cx.time - since);
            let answer = open.messages.last().map_or(0, |message| message.id.0);
            busy_words(secs, answer).into()
        }
    }
}

fn awaited(open: &OpenSession) -> String {
    let processes = open.details.processes.iter();
    let running = processes.filter(|p| p.is_awaited && p.status.is_running());
    let running: Vec<&str> = running.map(|p| p.command.as_str()).collect();
    match running[..] {
        [] => "Waiting for a command".into(),
        [only] => format!("Waiting for {}", short(only)),
        _ => format!("Waiting for {} commands", running.len()),
    }
}

fn short(command: &str) -> String {
    let line = command.lines().next().unwrap_or_default();
    match line.char_indices().nth(LONGEST_COMMAND) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line.to_owned(),
    }
}

fn draws(cx: &ViewContext<'_>, open: &OpenSession) -> bool {
    let last = open.messages.last();
    let answer = last.filter(|message| message.role == common::Role::Assistant);
    match answer.and_then(|message| message.blocks.last()) {
        Some(Block::Tool(call)) => {
            call.kind == ToolKind::Draw && call.status == ToolStatus::Running
        }
        Some(_) => false,
        None => {
            let model = cx.store.model(&cx.choice().model);
            model.is_some_and(|model| model.draws)
        }
    }
}

fn agents_at_work(open: &OpenSession) -> Option<String> {
    let agents = open.agents().into_iter();
    let agents = agents.filter(|agent| !agent.state.is_over());
    match agents.count() {
        0 => None,
        1 => Some("An agent is at work".into()),
        agents => Some(format!("{agents} agents are at work")),
    }
}

pub fn elapsed(secs: u64) -> String {
    match (secs / 3600, secs / 60 % 60, secs % 60) {
        (0, 0, secs) => format!("{secs}s"),
        (0, minutes, secs) => format!("{minutes}m {secs:02}s"),
        (hours, minutes, _) => format!("{hours}h {minutes:02}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(elapsed(12), "12s");
        assert_eq!(elapsed(65), "1m 05s");
        assert_eq!(elapsed(3 * 3600 + 4 * 60 + 9), "3h 04m");
    }

    #[test]
    fn a_long_command_is_shortened() {
        assert_eq!(short("cargo build\ncargo test"), "cargo build");
        assert_eq!(short(&"ă".repeat(60)), format!("{}…", "ă".repeat(48)));
    }
}
