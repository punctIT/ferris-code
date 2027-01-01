use common::client::store::PlanId;
use common::client::words::elapsed;
use common::{ProcessId, ProcessStatus, SessionId};

use crate::desk::{Action, Desk};
use crate::dialogs::pages::none;
use crate::look::{bold, colors, ink};
use crate::stage::rows::given;
use crate::text::markdown::read;
use crate::text::width::clean;
use crate::text::{Row, Run};

pub fn process(desk: &Desk, id: ProcessId, width: usize) -> Vec<Row> {
    let p = colors();
    let known = desk.talk().and_then(|talk| Some((talk, talk.process(id)?)));
    let Some((talk, process)) = known else {
        return vec![none("This process is over.")];
    };
    let (state, tint) = match process.status {
        ProcessStatus::Running => ("Running".to_owned(), p.accent_text),
        ProcessStatus::Exited(0) => ("Finished".to_owned(), p.green),
        ProcessStatus::Exited(code) => (format!("Ended with code {code}"), p.red),
        ProcessStatus::Stopped => ("Stopped".to_owned(), p.muted),
    };
    let mut rows = vec![Row::of(clean(&process.command), bold(p.strong))];
    let took = elapsed(talk.elapsed(process, desk.now()));
    let mut about = Row::new(vec![
        Run::new(state, ink(tint)),
        Run::new(format!(" · {took}"), ink(p.muted)),
    ]);
    if process.status.is_running() {
        let stop = Run::new("[ Stop ]", ink(p.red)).doing(Action::StopProcess(id));
        about.put_at_end(vec![stop], width);
    }
    rows.extend([about, Row::default()]);
    if process.output.is_empty() {
        rows.push(none("It has not written anything yet."));
    }
    rows.extend(given(&process.output, width));
    rows
}

pub fn plan(desk: &Desk, session: SessionId, id: PlanId, width: usize) -> Vec<Row> {
    let plan = desk.store.opened(session).and_then(|open| open.plan(id));
    match plan {
        Some(plan) => read(plan.text, width).rows,
        None => vec![none("This plan is no longer here.")],
    }
}
