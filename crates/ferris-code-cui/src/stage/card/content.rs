use common::client::words::{permission, plan};
use common::{Ask, AskAbout, FileView, Permission, ToolOutput};

use crate::desk::{Action, Desk, Dialog};
use crate::look::{bold, colors, ink};
use crate::stage::conversation::rows::{diff_rows, given};
use crate::text::markdown::{Page, rows_of};
use crate::text::wrapping::wrap_exactly;
use crate::text::{Row, Run};

const MOST_TARGET_LINES: usize = 40;

pub fn options(ask: &Ask) -> (Vec<String>, &'static str) {
    match &ask.about {
        AskAbout::Permission(asked) => {
            let (longer, _) = permission::longer_yes(asked);
            let options = ["Yes, this time", longer, "No"];
            let own_words = "No, and say what to do instead";
            (options.map(str::to_owned).to_vec(), own_words)
        }
        AskAbout::Question(question) if question.options.is_empty() => {
            (Vec::new(), "Write your answer")
        }
        AskAbout::Question(question) => (question.options.clone(), "Write another answer"),
        AskAbout::Plan => (plan::OPTIONS.map(str::to_owned).to_vec(), plan::OWN_WORDS),
    }
}

pub fn body(desk: &Desk, ask: &Ask, width: usize) -> Page {
    let p = colors();
    let mut page = Page {
        rows: Vec::new(),
        is_waiting: false,
    };
    if let Some(from) = &ask.from {
        let text = format!("Asked by the agent: {}", from.title);
        page.rows
            .extend(rows_of(&[Run::new(text, ink(p.muted))], width));
    }
    match &ask.about {
        AskAbout::Permission(permission) => about_permission(&mut page, permission, width),
        AskAbout::Question(question) => {
            let text = Run::new(&question.text, bold(p.strong));
            page.rows.extend(rows_of(&[text], width));
        }
        AskAbout::Plan => about_plan(&mut page, desk, width),
    }
    page
}

fn about_permission(page: &mut Page, asked: &Permission, width: usize) {
    let p = colors();
    let title = Run::new(permission::title(asked), bold(p.strong));
    page.rows.extend(rows_of(&[title], width));
    page.rows.push(Row::default());
    let target = asked.target.replace('\t', "    ");
    let lines = target.lines().take(MOST_TARGET_LINES);
    for line in lines {
        let line = [Run::new(line, ink(p.code_text))];
        let rows = wrap_exactly(&line, width).into_iter();
        page.rows
            .extend(rows.map(|row| Row::new(row).on(p.code_bg, 0)));
    }
    let hidden = target.lines().count().saturating_sub(MOST_TARGET_LINES);
    if hidden > 0 {
        let more = format!("… {hidden} more lines");
        page.rows.push(Row::of(more, ink(p.yellow)));
    }
    match &asked.preview {
        ToolOutput::Diff(diff) if !diff.lines.is_empty() => {
            let lang = FileView::lang_of(&asked.target);
            let (rows, is_waiting) = diff_rows(diff, &lang, width);
            page.rows.extend(rows);
            page.is_waiting = is_waiting;
        }
        ToolOutput::Text(lines) => page.rows.extend(given(lines, width)),
        _ => {}
    }
    page.rows.push(Row::default());
    let why = Run::new(permission::reason(asked), ink(p.secondary));
    page.rows.extend(rows_of(&[why], width));
}

fn about_plan(page: &mut Page, desk: &Desk, width: usize) {
    let p = colors();
    page.rows.push(Row::of(plan::TITLE, bold(p.strong)));
    let note = Run::new(plan::NOTE, ink(p.secondary));
    page.rows.extend(rows_of(&[note], width));
    let Some(talk) = desk.talk() else {
        return;
    };
    if let Some(plan) = talk.plans().last() {
        let look = Action::Ask(Dialog::Plan(talk.summary.id, plan.id));
        let button = Run::new("[ Read the plan ]", ink(p.accent_text)).doing(look);
        page.rows.push(Row::new(vec![button]));
    }
}
