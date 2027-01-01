use appcui::graphics::{CharAttribute, CharFlags, Color};
use common::{Task, TaskState};

use crate::look::{bold, colors, ink};
use crate::text::markdown::rows_of;
use crate::text::{Row, Run};

pub fn rows(tasks: &[Task], width: usize) -> Vec<Row> {
    let p = colors();
    let done = tasks.iter().filter(|task| task.state == TaskState::Done);
    let head = Row::new(vec![
        Run::new("Tasks", bold(p.text)),
        Run::new(
            format!("  {} of {}", done.count(), tasks.len()),
            ink(p.muted),
        ),
    ]);
    let mut rows = vec![head];
    for task in tasks {
        let (sign, look) = mark(task.state);
        let text = Run::new(&task.label, look);
        let mut lines = rows_of(&[text], width.saturating_sub(4));
        for (i, line) in lines.iter_mut().enumerate() {
            let sign = if i == 0 {
                sign.clone()
            } else {
                Run::new("    ", look)
            };
            line.put_before(&[sign]);
        }
        rows.extend(lines);
    }
    rows
}

pub fn mark(state: TaskState) -> (Run, CharAttribute) {
    let p = colors();
    match state {
        TaskState::Pending => (Run::new("  ○ ", ink(p.muted)), ink(p.secondary)),
        TaskState::Active => (Run::new("  ◉ ", ink(p.accent_text)), bold(p.strong)),
        TaskState::Done => {
            let over = CharAttribute::new(p.muted, Color::Transparent, CharFlags::StrikeThrough);
            (Run::new("  ✓ ", ink(p.green)), over)
        }
    }
}
