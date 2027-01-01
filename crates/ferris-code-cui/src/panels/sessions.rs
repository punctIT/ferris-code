use appcui::graphics::{CharAttribute, CharFlags, Color};
use common::{Activity, SessionId, SessionKind, SessionSummary, Workspace};

use crate::desk::{Action, Desk};
use crate::look::{bold, colors, ink};
use crate::text::width::{clean, cut};
use crate::text::{Row, Run};

const MOST: usize = 5;
const SIGN: &str = "  ";
const ASKS: &str = "? ";

struct Group<'a> {
    name: String,
    workspace: Option<&'a Workspace>,
    sessions: Vec<&'a SessionSummary>,
}

pub fn rows(desk: &Desk, width: usize) -> Vec<Row> {
    let p = colors();
    let is_new = desk.shown.is_none();
    let look = if is_new { bold(p.strong) } else { ink(p.text) };
    let (words, nothing) = match desk.kind {
        SessionKind::Code => ("New session", "No sessions yet"),
        SessionKind::Chat => ("New chat", "No chats yet"),
    };
    let mut new = Row::new(vec![
        Run::new("+ ", ink(p.accent_text)),
        Run::new(cut(words, width.saturating_sub(2)), look),
    ]);
    new.back = is_new.then_some(p.selected);
    let mut rows = vec![Row::default(), tabs(desk), Row::default()];
    rows.push(new.doing(Action::NewSession));
    let groups = groups(desk);
    if groups.is_empty() && desk.store.ready() {
        let nothing = cut(&format!("{SIGN}{nothing}"), width);
        rows.extend([Row::default(), Row::of(nothing, ink(p.muted))]);
    }
    for group in groups {
        rows.push(Row::default());
        let is_folded = desk.is_folded(&group.name);
        rows.push(heading(&group, is_folded, width));
        if !is_folded {
            rows.extend(inside(desk, &group, width));
        }
    }
    rows
}

fn tabs(desk: &Desk) -> Row {
    let p = colors();
    let mut runs = Vec::new();
    for (kind, name) in [(SessionKind::Chat, " Chat "), (SessionKind::Code, " Code ")] {
        let is_here = desk.kind == kind;
        let look = if is_here {
            CharAttribute::new(p.accent_text, p.selected, CharFlags::Bold)
        } else {
            ink(p.muted)
        };
        runs.push(Run::new(name, look).doing(Action::SetKind(kind)));
        let (sign, tint) = if is_here {
            (SIGN, p.muted)
        } else {
            news(desk, kind)
        };
        runs.push(Run::new(sign, ink(tint)));
    }
    Row::new(runs)
}

pub fn news(desk: &Desk, kind: SessionKind) -> (&'static str, Color) {
    let signs = desk.store.sessions_of(kind).map(|one| sign(one.activity));
    let signs = signs.filter(|(sign, _)| *sign != SIGN);
    let most_urgent = signs.min_by_key(|(sign, _)| *sign != ASKS);
    most_urgent.unwrap_or((SIGN, colors().muted))
}

fn groups(desk: &Desk) -> Vec<Group<'_>> {
    let mut groups: Vec<Group<'_>> = Vec::new();
    for session in desk.store.sessions_of(desk.kind) {
        let name = session.group_label();
        match groups.iter_mut().find(|group| group.name == name) {
            Some(group) => group.sessions.push(session),
            None => groups.push(Group {
                workspace: session.workspace.as_ref().filter(|_| !session.pinned),
                sessions: vec![session],
                name,
            }),
        }
    }
    groups.sort_by_key(|group| group.name != "pinned");
    groups
}

fn heading(group: &Group<'_>, is_folded: bool, width: usize) -> Row {
    let p = colors();
    let sign = if is_folded { "▸ " } else { SIGN };
    let name = clean(group.name.trim_end_matches('/'));
    let mut row = Row::new(vec![
        Run::new(sign, ink(p.muted)),
        Run::new(cut(&name, width.saturating_sub(11)), ink(p.muted)),
    ]);
    if is_folded {
        let count = format!("  {}", group.sessions.len());
        row.runs.push(Run::new(count, ink(p.disabled)));
    }
    if let Some(workspace) = group.workspace {
        let add = Run::new("  +", ink(p.muted));
        let add = add.doing(Action::NewIn(workspace.folder.clone()));
        row.put_at_end(vec![add], width);
    }
    row.doing(Action::Fold(group.name.clone()))
}

fn inside(desk: &Desk, group: &Group<'_>, width: usize) -> Vec<Row> {
    let is_wanted = |session: &SessionSummary| {
        Some(session.id) == desk.shown || !matches!(session.activity, Activity::Idle)
    };
    let count = group.sessions.len();
    let shows_all = count <= MOST + 1 || desk.unrolled.contains(&group.name);
    let sessions = group.sessions.iter().enumerate();
    let shown =
        sessions.filter(|(place, session)| shows_all || *place < MOST || is_wanted(session));
    let mut rows: Vec<Row> = shown
        .map(|(_, session)| row(desk.shown, session, width))
        .collect();
    if rows.len() < count {
        let all = cut(&format!("{SIGN}All {count}"), width);
        let all = Row::of(all, ink(colors().accent_text));
        rows.push(all.doing(Action::ShowAll(group.name.clone())));
    }
    rows
}

fn sign(activity: Activity) -> (&'static str, Color) {
    let p = colors();
    match activity {
        Activity::NeedsInput => (ASKS, p.yellow),
        Activity::Offline => ("! ", p.red),
        Activity::Done => ("✓ ", p.green),
        activity if activity.is_busy() => ("● ", p.accent),
        _ => (SIGN, p.muted),
    }
}

fn row(shown: Option<SessionId>, session: &SessionSummary, width: usize) -> Row {
    let p = colors();
    let is_shown = shown == Some(session.id);
    let (sign, tint) = sign(session.activity);
    let look = if is_shown {
        bold(p.strong)
    } else {
        ink(p.secondary)
    };
    let title = cut(&clean(&session.title), width.saturating_sub(2));
    let mut row = Row::new(vec![Run::new(sign, ink(tint)), Run::new(title, look)]);
    row.back = is_shown.then_some(p.selected);
    row.doing(Action::Open(session.id))
}
