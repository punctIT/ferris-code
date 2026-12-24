use eframe::egui::style::ScrollAnimation;
use eframe::egui::{
    Align, Align2, Color32, Frame, Id, Margin, Painter, Pos2, Rect, ScrollArea, Ui, Vec2, pos2,
    vec2,
};

use common::{SessionId, TeamTask, TeamTaskState};

use crate::state::{Action, TeamLook};
use crate::ui::theme::{self, color};
use crate::ui::{icons, motion, widgets};
use crate::views::ViewContext;
use crate::views::session::conversation;

const HEADER: f32 = 34.0;
const ROW: f32 = 32.0;
const SIDE: f32 = 6.0;
const END: f32 = 12.0;
const TEXT: f32 = 26.0;
const MOST_WHO: f32 = 0.4;

pub(super) fn tasks(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    session: SessionId,
    tasks: &[TeamTask],
    most: f32,
) {
    let id = Id::unique(("tasks of the team", session.0));
    let view = cx.state.preview.drafts.get(&session).map(|d| &d.team);
    let is_open = view.is_none_or(|view| !view.hides_tasks);
    let openness = motion::unfolded(ui.ctx(), id, is_open, cx.state.reduce_motion);
    if header(ui, tasks, openness) {
        let look = TeamLook::Tasks;
        cx.act(Action::LookAtTeam { session, look });
    }
    widgets::fold(ui, id.with("rows"), openness, |ui| {
        ScrollArea::vertical()
            .id_salt(id)
            .max_height(most)
            .min_scrolled_height(most)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let next = tasks.iter().find(|task| !task.state.is_over());
                let next = next.map(|task| task.number);
                let goes_on = is_new(ui, id.with("next"), next);
                for task in tasks {
                    let shown = row(ui, cx, session, task);
                    if goes_on && next == Some(task.number) {
                        ui.scroll_to_rect_animation(
                            shown,
                            Some(Align::TOP),
                            ScrollAnimation::none(),
                        );
                    }
                }
            });
    });
}

fn is_new(ui: &Ui, id: Id, next: Option<u32>) -> bool {
    if ui.rect_contains_pointer(ui.clip_rect()) {
        return false;
    }
    let known = ui.data_mut(|data| data.get_temp::<Option<u32>>(id));
    if known != Some(next) {
        ui.data_mut(|data| data.insert_temp(id, next));
    }
    known != Some(next)
}

fn header(ui: &mut Ui, tasks: &[TeamTask], openness: f32) -> bool {
    let over = tasks.iter().filter(|task| task.state.is_over()).count();
    let count = format!("{over}/{}", tasks.len());
    let shown = widgets::row(ui, HEADER, "Tasks", |p, rect, hovered| {
        let middle = rect.center().y;
        let left = pos2(rect.left() + SIDE, middle);
        let font = theme::medium(14.0);
        let title = p.text(left, Align2::LEFT_CENTER, "Tasks", font, color::text());
        let chevron = pos2(title.right() + 12.0, middle);
        let chevron = Rect::from_center_size(chevron, Vec2::splat(12.0));
        let tint = match hovered {
            true => color::secondary(),
            false => color::muted(),
        };
        icons::chevron(p, chevron, openness, tint);
        let right = pos2(rect.right() - END, middle);
        let font = theme::mono(12.5);
        p.text(right, Align2::RIGHT_CENTER, count, font, color::muted());
    });
    shown.clicked()
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, session: SessionId, task: &TeamTask) -> Rect {
    let view = cx.state.preview.drafts.get(&session).map(|d| &d.team);
    let is_open = view.is_some_and(|view| view.is_open(task.number));
    let place = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), ROW));
    if !is_open && !ui.is_rect_visible(place) {
        ui.allocate_space(place.size());
        return place;
    }
    let look = (cx.time, cx.state.reduce_motion);
    let label = format!("{}. {}", task.number, task.label());
    let mut says_all = task.label() == task.text.trim();
    let shown = widgets::row(ui, ROW, &label, |p, rect, _| {
        let middle = rect.center().y;
        let tint = mark(p, task.state, pos2(rect.left() + SIDE + 7.0, middle), look);
        let end = rect.right() - END;
        let left = rect.left() + TEXT;
        let who = beside(task);
        let most = (end - left) * MOST_WHO;
        let who = widgets::truncated(p, &who, theme::sans(12.5), color::muted(), most);
        let from = end - who.size().x;
        p.galley(pos2(from, middle - who.size().y / 2.0), who, color::muted());
        let room = from - 10.0 - left;
        let label = widgets::truncated(p, &label, theme::sans(13.5), tint, room);
        says_all &= !label.elided;
        p.galley(pos2(left, middle - label.size().y / 2.0), label, tint);
    });
    if shown.clicked() {
        let look = TeamLook::Task(task.number);
        cx.act(Action::LookAtTeam { session, look });
    }
    if is_open {
        ui.push_id(("task", task.number), |ui| whole(ui, cx, task, says_all));
    }
    shown.rect
}

fn whole(ui: &mut Ui, cx: &mut ViewContext<'_>, task: &TeamTask, is_said: bool) {
    let margin = Margin {
        left: TEXT as i8,
        right: END as i8,
        top: 2,
        bottom: 12,
    };
    Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        let result = task.result.as_ref();
        let shows_text = !is_said || result.is_none();
        if shows_text {
            conversation::answer_text(ui, cx, &task.text);
        }
        if let Some(result) = result {
            if shows_text {
                widgets::divider(ui, 0.0);
            }
            conversation::answer_text(ui, cx, result);
        }
    });
}

fn mark(p: &Painter, state: TeamTaskState, at: Pos2, (time, still): (f64, bool)) -> Color32 {
    match state {
        TeamTaskState::Waits | TeamTaskState::Free => widgets::waiting_badge(p, at, 5.5),
        TeamTaskState::Taken => widgets::pulse(p, at, time, still),
        TeamTaskState::Done => widgets::check_badge(p, at, 7.0),
        TeamTaskState::Failed => widgets::failed_badge(p, at, 7.0),
    }
    match state {
        TeamTaskState::Taken => color::text(),
        TeamTaskState::Done => color::muted(),
        _ => color::secondary(),
    }
}

fn beside(task: &TeamTask) -> String {
    let who = task.who.as_ref().or(task.only.as_ref());
    match (task.state, who) {
        (TeamTaskState::Waits, _) => {
            let after: Vec<String> = task.after.iter().map(u32::to_string).collect();
            format!("after {}", after.join(", "))
        }
        (_, who) => who.cloned().unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_says_whom_or_what_it_waits_for() {
        let mut task = TeamTask {
            number: 3,
            after: vec![1, 2],
            only: Some("QA".into()),
            ..TeamTask::default()
        };
        assert_eq!(beside(&task), "after 1, 2");
        task.state = TeamTaskState::Free;
        assert_eq!(beside(&task), "QA");
        task.only = None;
        assert_eq!(beside(&task), "");
        (task.state, task.who) = (TeamTaskState::Done, Some("Agent 2".into()));
        assert_eq!(beside(&task), "Agent 2");
    }
}
