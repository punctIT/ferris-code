use common::{FileView, ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::desk::{Action, Dialog};
use crate::look::{bold, colors, ink};
use crate::stage::conversation::rows::diff::diff_rows;
use crate::stage::conversation::rows::output::{given, printed};
use crate::stage::conversation::rows::{Place, messages};
use crate::text::markdown::{Page, read};
use crate::text::width::{clean, cut, width_of};
use crate::text::{Row, Run};

const SHORT_DIFF: usize = 14;
const INSET: usize = 2;

pub fn tool(place: &Place<'_>, call: &ToolCall) -> Page {
    let (has_body, usually) = match &call.output {
        ToolOutput::None | ToolOutput::Picture(_) => (false, false),
        ToolOutput::Diff(diff) => (true, diff.lines.len() <= SHORT_DIFF),
        ToolOutput::Terminal(lines) => (!lines.is_empty(), false),
        ToolOutput::Text(lines) => (!lines.is_empty(), call.kind == ToolKind::Ask),
        ToolOutput::Markdown(text) => (!text.is_empty(), false),
    };
    let is_open = has_body && place.desk.is_open(place.key, usually);
    let mut head = head(place, call, has_body, is_open);
    head.pulses = call.status == ToolStatus::Running;
    head.act = act_of(place, call, has_body).map(Into::into);
    let mut page = Page {
        rows: vec![head],
        is_waiting: false,
    };
    let inside = place.width.saturating_sub(INSET);
    let mut body = match &call.output {
        ToolOutput::Diff(diff) if is_open => {
            let lang = FileView::lang_of(&call.target);
            let (rows, is_waiting) = diff_rows(diff, &lang, inside);
            page.is_waiting = is_waiting;
            rows
        }
        ToolOutput::Terminal(lines) => {
            let shows = is_open || matches!(call.status, ToolStatus::Running | ToolStatus::Failed);
            let rows = shows.then(|| printed(lines, is_open, inside));
            rows.unwrap_or_default()
        }
        ToolOutput::Text(lines) if is_open => given(lines, inside),
        ToolOutput::Markdown(text) if is_open => {
            let read = read(text, inside);
            page.is_waiting = read.is_waiting;
            read.rows
        }
        ToolOutput::Picture(picture) => vec![messages::picture(picture)],
        _ => Vec::new(),
    };
    for row in &mut body {
        let space = Run::new(" ".repeat(INSET), ink(colors().muted));
        row.indent(&[space], false);
    }
    page.rows.extend(body);
    page
}

fn act_of(place: &Place<'_>, call: &ToolCall, has_body: bool) -> Option<Action> {
    match call.kind {
        ToolKind::Plan if has_body => {
            let plan = common::client::store::PlanId {
                message: place.key.message,
                block: place.key.block,
            };
            Some(Action::Ask(Dialog::Plan(place.key.session, plan)))
        }
        ToolKind::Show => Some(Action::OpenLink(call.target.clone())),
        _ => has_body.then_some(Action::Toggle(place.key)),
    }
}

fn head(place: &Place<'_>, call: &ToolCall, has_body: bool, is_open: bool) -> Row {
    let p = colors();
    let sign = match (has_body, is_open) {
        (true, true) => "▾ ",
        (true, false) => "▸ ",
        (false, _) => "· ",
    };
    let label = call.kind.label();
    let end = status(call);
    let taken: usize = end.iter().map(|run| width_of(&run.text)).sum();
    let left = place.width.saturating_sub(taken + label.len() + 5);
    let target = call.target.lines().next().unwrap_or_default();
    let target = clean(target);
    let mut row = Row::new(vec![
        Run::new(sign, ink(p.muted)),
        Run::new(label, bold(p.text)),
        Run::new(" ", ink(p.muted)),
        Run::new(cut(&target, left), ink(p.secondary)),
    ]);
    row.put_at_end(end, place.width);
    row
}

fn status(call: &ToolCall) -> Vec<Run> {
    let p = colors();
    let note = call.note.as_deref();
    let words = |text: &str, color| vec![Run::new(text, ink(color))];
    match call.status {
        ToolStatus::Waiting => words("? Waiting for you", p.yellow),
        ToolStatus::Running => words("● Running", p.secondary),
        ToolStatus::Denied => {
            let usual = match call.kind {
                ToolKind::Ask => "Not answered",
                ToolKind::Plan => "Not approved",
                _ => "Not allowed",
            };
            words(note.unwrap_or(usual), p.muted)
        }
        ToolStatus::Failed => words(&format!("✗ {}", note.unwrap_or("Failed")), p.red),
        ToolStatus::Passed => passed(call, note),
    }
}

fn passed(call: &ToolCall, note: Option<&str>) -> Vec<Run> {
    let p = colors();
    if let Some((added, removed)) = call.diff_stats() {
        let mut runs = vec![Run::new(format!("+{added}"), ink(p.green))];
        if removed > 0 {
            runs.push(Run::new(format!(" -{removed}"), ink(p.red)));
        }
        return runs;
    }
    match (note, call.kind) {
        (Some(note), _) => vec![Run::new(note, ink(p.muted))],
        (None, ToolKind::Command | ToolKind::Check) => {
            vec![Run::new("✓ Passed", ink(p.green))]
        }
        (None, ToolKind::Plan) => vec![Run::new("✓ Approved", ink(p.green))],
        _ => Vec::new(),
    }
}
