use common::client::words::elapsed;
use common::{ChangedBy, Picture, Thoughts};

use crate::desk::{Action, Dialog};
use crate::look::{colors, ink, italic};
use crate::stage::conversation::rows::Place;
use crate::text::markdown::{Page, rows_of};
use crate::text::{Row, Run};

pub fn asked(text: &str, width: usize) -> Vec<Row> {
    let p = colors();
    let edge = Run::new("▌ ", ink(p.accent));
    let text = [Run::new(text.trim().replace('\t', "    "), ink(p.strong))];
    let mut rows = rows_of(&text, width.saturating_sub(3));
    for row in &mut rows {
        row.put_before(std::slice::from_ref(&edge));
        (row.back, row.back_from) = (Some(p.surface), 1);
    }
    rows
}

pub fn thoughts(place: &Place<'_>, thoughts: &Thoughts) -> Page {
    let p = colors();
    let shows = place.desk.shows_thinking.contains(&place.key.session);
    let is_open = place.desk.is_open(place.key, shows) && !thoughts.text.trim().is_empty();
    let label = match thoughts.seconds {
        Some(seconds) => format!("Thought for {}", elapsed(seconds.max(1).into())),
        None => "Thinking".to_owned(),
    };
    let sign = if is_open { "▾ " } else { "▸ " };
    let runs = vec![
        Run::new(sign, ink(p.muted)),
        Run::new(label, italic(p.muted)),
    ];
    let mut rows = vec![Row::new(runs).doing(Action::Toggle(place.key))];
    if is_open {
        let text = [Run::new(thoughts.text.trim(), italic(p.muted))];
        let mut words = rows_of(&text, place.width.saturating_sub(4));
        for row in &mut words {
            row.put_before(&[Run::new("  ▏ ", ink(p.border))]);
        }
        rows.extend(words);
    }
    Page {
        rows,
        is_waiting: false,
    }
}

pub fn picture(picture: &Picture) -> Row {
    let p = colors();
    let size = format!("  {} × {}", picture.width, picture.height);
    Row::new(vec![
        Run::new("▣ ", ink(p.blue)),
        Run::new(&picture.name, ink(p.text)),
        Run::new(size, ink(p.muted)),
    ])
}

pub fn changed_files(changed: ChangedBy) -> Row {
    let p = colors();
    let text = match changed.files {
        1 => "1 file changed".to_owned(),
        files => format!("{files} files changed"),
    };
    let button = |words: &str, act| Run::new(words, ink(p.accent_text)).doing(act);
    Row::new(vec![
        Run::new("± ", ink(p.green)),
        Run::new(text, ink(p.secondary)),
        Run::new("   ", ink(p.muted)),
        button("[ Review ]", Action::Ask(Dialog::Changes)),
        Run::new(" ", ink(p.muted)),
        button(
            "[ Undo ]",
            Action::Ask(Dialog::Undo(changed.message, changed.files)),
        ),
    ])
}
