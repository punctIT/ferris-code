use std::time::Duration;

use common::{Diff, DiffLine, DiffLineKind};
use similar::{ChangeTag, TextDiff};

const AROUND: usize = 3;
const MOST_LINES: usize = 600;
const PATIENCE: Duration = Duration::from_millis(500);

pub fn diff(before: &str, after: &str) -> Diff {
    let found = TextDiff::configure()
        .timeout(PATIENCE)
        .diff_lines(before, after);
    let mut diff = Diff::default();
    let mut left_out = 0;
    for (i, group) in found.grouped_ops(AROUND).iter().enumerate() {
        if i > 0 && diff.lines.len() < MOST_LINES {
            diff.lines.push(gap(String::new()));
        }
        for change in group.iter().flat_map(|part| found.iter_changes(part)) {
            let (kind, place) = match change.tag() {
                ChangeTag::Equal => (DiffLineKind::Context, change.new_index()),
                ChangeTag::Insert => (DiffLineKind::Added, change.new_index()),
                ChangeTag::Delete => (DiffLineKind::Removed, change.old_index()),
            };
            diff.added += u32::from(kind == DiffLineKind::Added);
            diff.removed += u32::from(kind == DiffLineKind::Removed);
            if diff.lines.len() >= MOST_LINES {
                left_out += 1;
                continue;
            }
            diff.lines.push(DiffLine {
                kind,
                number: number(place),
                text: change.value().trim_end_matches(['\r', '\n']).to_owned(),
            });
        }
    }
    if left_out > 0 {
        diff.lines.push(gap(format!("{left_out} more lines")));
    }
    diff
}

fn gap(text: String) -> DiffLine {
    DiffLine {
        kind: DiffLineKind::Gap,
        number: 0,
        text,
    }
}

fn number(place: Option<usize>) -> u32 {
    let line = place.map_or(0, |place| place + 1);
    u32::try_from(line).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use DiffLineKind::{Added, Context, Gap, Removed};

    #[test]
    fn far_changes_have_a_gap_between_them() {
        let before: String = (1..=20).map(|n| format!("{n}\n")).collect();
        let after = before.replace("2\n3\n", "2\nthree\n").replace("19\n", "");
        let diff = diff(&before, &after);
        assert_eq!((diff.added, diff.removed), (1, 2));
        let short: Vec<_> = diff.lines.iter().map(|l| (l.kind, l.number)).collect();
        let expected = [
            (Context, 1),
            (Context, 2),
            (Removed, 3),
            (Added, 3),
            (Context, 4),
            (Context, 5),
            (Context, 6),
            (Gap, 0),
            (Context, 16),
            (Context, 17),
            (Context, 18),
            (Removed, 19),
            (Context, 19),
        ];
        assert_eq!(short, expected);
    }

    #[test]
    fn a_very_long_change_is_counted_whole_and_shown_in_part() {
        let after = "line\n".repeat(1000);
        let diff = diff("", &after);
        assert_eq!((diff.added, diff.removed), (1000, 0));
        assert_eq!(diff.lines.len(), MOST_LINES + 1);
        assert_eq!(diff.lines[MOST_LINES].text, "400 more lines");
    }
}
