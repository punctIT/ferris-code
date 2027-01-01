use common::{Block, Diff, FileView, ToolOutput, ToolStatus};

use crate::desk::Desk;
use crate::dialogs::pages::none;
use crate::look::{bold, colors, ink};
use crate::stage::rows::diff_rows;
use crate::text::width::clean;
use crate::text::{Row, Run};

pub fn rows(desk: &Desk, width: usize) -> Vec<Row> {
    let p = colors();
    let Some(open) = desk.open() else {
        return Vec::new();
    };
    if open.details.changes.is_empty() {
        return vec![none("Nothing was changed yet.")];
    }
    let blocks = open.messages.iter().flat_map(|message| &message.blocks);
    let diffs: Vec<(&str, &Diff)> = blocks.filter_map(diff_of).collect();
    let mut rows = Vec::new();
    for change in &open.details.changes {
        if !rows.is_empty() {
            rows.push(Row::default());
        }
        rows.push(Row::new(vec![
            Run::new(clean(&change.path), bold(p.strong)),
            Run::new(format!("  +{}", change.added), ink(p.green)),
            Run::new(format!(" -{}", change.removed), ink(p.red)),
        ]));
        let lang = FileView::lang_of(&change.path);
        let own = diffs.iter().filter(|(path, _)| is_same(path, &change.path));
        for (_, diff) in own {
            rows.extend(diff_rows(diff, &lang, width).0);
        }
    }
    rows
}

fn diff_of(block: &Block) -> Option<(&str, &Diff)> {
    match block {
        Block::Tool(call) if call.status == ToolStatus::Passed => match &call.output {
            ToolOutput::Diff(diff) => Some((call.target.as_str(), diff)),
            _ => None,
        },
        _ => None,
    }
}

fn is_same(one: &str, other: &str) -> bool {
    let plain = |path: &str| path.replace('\\', "/");
    plain(one) == plain(other)
}
