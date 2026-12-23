use std::time::Duration;

use eframe::egui::Ui;

use common::{Process, ProcessStatus};

use crate::state::store::OpenSession;
use crate::state::{Action, DetailsList, PreviewKind};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::side_panels::details::duration;
use crate::views::side_panels::details::parts::entry::{Clicked, Entry};
use crate::views::side_panels::details::parts::section::section;

pub(in crate::views::side_panels::details) fn processes(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let list = &open.details.processes;
    let running = list.iter().filter(|p| p.status.is_running()).count();
    let note = match (list.len(), running) {
        (0, _) => "none".to_owned(),
        (_, 0) => "all finished".to_owned(),
        (_, n) => format!("{n} running"),
    };
    section(ui, cx, DetailsList::Processes, &note, |ui, cx| {
        for process in list {
            row(ui, cx, open, process);
        }
        if running > 0 {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    });
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, process: &Process) {
    let elapsed = duration(open.elapsed(process, cx.time));
    let (status, tint) = match process.status {
        ProcessStatus::Running => (elapsed, color::muted()),
        ProcessStatus::Exited(0) => (format!("exit 0 · {elapsed}"), color::green()),
        ProcessStatus::Exited(code) => (format!("exit {code} · {elapsed}"), color::red()),
        ProcessStatus::Stopped => (format!("stopped · {elapsed}"), color::muted()),
    };
    let last = process.last_line();
    let entry = Entry {
        title: (&process.command, theme::mono(12.5)),
        detail: last.map(|line| (line, theme::mono(11.5))),
        status: (&status, tint),
        can_stop: process.status.is_running(),
        hint: "Show output",
    };
    let clicked = entry.show(ui, |p, at| match process.status {
        ProcessStatus::Running => {
            widgets::spinner(p, at, 5.5, cx.time, cx.state.reduce_motion);
        }
        ProcessStatus::Exited(0) => widgets::check_badge(p, at, 7.0),
        ProcessStatus::Exited(_) => widgets::failed_badge(p, at, 7.0),
        ProcessStatus::Stopped => widgets::stopped_badge(p, at),
    });
    match clicked {
        Some(Clicked::Open) => cx.act(Action::OpenPreview(PreviewKind::Process(process.id))),
        Some(Clicked::Stop) => cx.act(Action::StopProcess(process.id)),
        None => {}
    }
}
