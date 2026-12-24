use common::SessionSummary;

use crate::views::popups::search::RECENT;

pub(super) fn marks(title: &str, query: &str) -> Vec<bool> {
    let mut marks = vec![false; title.len()];
    let lower = title.to_lowercase();
    if lower.len() != title.len() {
        return marks;
    }
    for term in query.split_whitespace().map(str::to_lowercase) {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(&term) {
            let start = from + pos;
            for m in &mut marks[start..start + term.len()] {
                *m = true;
            }
            from = start + term.len().max(1);
        }
    }
    marks
}

pub fn matches<'a>(
    sessions: impl Iterator<Item = &'a SessionSummary>,
    query: &str,
) -> Vec<&'a SessionSummary> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return sessions.take(RECENT).collect();
    }
    let mut found: Vec<(u8, usize, &SessionSummary)> = sessions
        .enumerate()
        .filter_map(|(i, s)| {
            let title = s.title.to_lowercase();
            let group = s.group_label().to_lowercase();
            if !terms.iter().all(|t| title.contains(t) || group.contains(t)) {
                return None;
            }
            let rank = if title.starts_with(&terms[0]) {
                0
            } else if terms.iter().all(|t| title.contains(t)) {
                1
            } else {
                2
            };
            Some((rank, i, s))
        })
        .collect();
    found.sort_by_key(|(rank, i, _)| (*rank, *i));
    found.into_iter().map(|(_, _, s)| s).collect()
}

#[cfg(test)]
mod tests {
    use common::{Activity, SessionId, SessionKind, SessionSummary};

    use super::{marks, matches};

    fn session(id: u64, title: &str) -> SessionSummary {
        SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Chat,
            title: title.into(),
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
            parent: None,
            aside: false,
            choice: None,
        }
    }

    #[test]
    fn finds_and_ranks() {
        let list = [
            session(1, "Explain Rust lifetimes"),
            session(2, "Rust ownership notes"),
            session(3, "Tokio select! example"),
        ];
        let titles = |q: &str| -> Vec<String> {
            matches(list.iter(), q)
                .iter()
                .map(|s| s.title.clone())
                .collect()
        };
        assert_eq!(
            titles("rust"),
            ["Rust ownership notes", "Explain Rust lifetimes"]
        );
        assert_eq!(titles("rust life"), ["Explain Rust lifetimes"]);
        assert!(titles("nothing here").is_empty());
        assert_eq!(titles("").len(), 3);
    }

    #[test]
    fn marks_matches() {
        let m = marks("Rust ownership", "OWN");
        assert!(!m[4] && m[5] && m[6] && m[7] && !m[8]);
    }
}
