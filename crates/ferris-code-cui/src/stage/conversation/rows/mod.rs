mod agents;
mod diff;
mod messages;
mod output;
mod tasks;
mod tool;

use common::client::words::elapsed;
use common::{Block, Notice, Remedy, Role};

use crate::desk::{Action, BlockKey, Desk, Dialog};
use crate::look::{colors, ink};
use crate::text::markdown::{Page, code_rows, read, rows_of};
use crate::text::{Row, Run};

pub use agents::{letter as words_of_a_letter, words as words_of_an_agent};
pub use diff::diff_rows;
pub use messages::changed_files;
pub use output::given;
pub use tasks::mark as mark_of_a_task;

pub struct Place<'a> {
    pub desk: &'a Desk,
    pub key: BlockKey,
    pub role: Role,
    pub width: usize,
}

pub fn block(place: &Place<'_>, block: &Block) -> Page {
    let rows = match block {
        Block::Text(text) if place.role == Role::User => messages::asked(text, place.width),
        Block::Text(text) => return read(text.trim(), place.width),
        Block::Code { lang, code } => {
            let (rows, is_waiting) = code_rows(lang, code, place.width);
            return Page { rows, is_waiting };
        }
        Block::Tool(call) => return tool::tool(place, call),
        Block::Thoughts(thoughts) => return messages::thoughts(place, thoughts),
        Block::Picture(picture) => vec![messages::picture(picture)],
        Block::Agent(agent) => agents::card(agent, place.width),
        Block::Letter(letter) => return agents::letter(letter, place.width),
        Block::Tasks(tasks) => tasks::rows(tasks, place.width),
        Block::Notice(notice) => self::notice(notice, place.width),
    };
    Page {
        rows,
        is_waiting: false,
    }
}

pub fn is_tight(block: &Block) -> bool {
    matches!(
        block,
        Block::Tool(_) | Block::Thoughts(_) | Block::Agent(_) | Block::Picture(_)
    )
}

fn notice(notice: &Notice, width: usize) -> Vec<Row> {
    let p = colors();
    let mut rows = rows_of(
        &[Run::new(&notice.text, ink(p.yellow))],
        width.saturating_sub(2),
    );
    for (i, row) in rows.iter_mut().enumerate() {
        let edge = if i == 0 { "! " } else { "  " };
        row.put_before(&[Run::new(edge, ink(p.yellow))]);
    }
    let (words, act) = match notice.remedy {
        Some(Remedy::TryAgain) => ("[ Try again ]", Action::Retry),
        Some(Remedy::CheckProviders) => ("[ Check providers ]", Action::Ask(Dialog::Providers)),
        Some(Remedy::SeeUsage(_)) => ("[ See usage ]", Action::Run(crate::desk::Command::Usage)),
        None => return rows,
    };
    let space = Run::new("  ", ink(p.muted));
    let button = Run::new(words, ink(p.accent_text)).doing(act);
    rows.push(Row::new(vec![space, button]));
    rows
}

pub fn took(seconds: u32) -> String {
    elapsed(seconds.into())
}
