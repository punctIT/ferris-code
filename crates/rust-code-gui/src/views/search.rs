use eframe::egui::{
    self, Align2, Color32, CursorIcon, Frame, Id, Key, Margin, Modal, Modifiers, Pos2, Rect,
    RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, WidgetInfo,
    text::{LayoutJob, TextFormat},
    vec2,
};

use common::{Activity, SessionKind, SessionSummary};

use super::{Ctx, popup_frame};
use crate::anim;
use crate::icons::{self, Icon};
use crate::state::{Action, SearchState};
use crate::store::is_busy;
use crate::theme::{self, color};
use crate::widgets;

const WIDTH: f32 = 640.0;
const ROW: f32 = 44.0;
const VISIBLE_ROWS: f32 = 8.5;
const RECENT: usize = 8;

pub fn show(ctx: &egui::Context, cx: &mut Ctx<'_>) {
    let t = anim::openness(
        ctx,
        Id::unique("search-open"),
        cx.state.search.open,
        cx.state.reduce_motion,
    );
    if !cx.state.search.open {
        return;
    }
    let store = cx.store;
    let results = matches(store.sessions.iter(), &cx.state.search.query);
    let (down, up, enter) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::Enter),
        )
    });
    let search = &mut cx.state.search;
    let count = results.len();
    if count == 0 {
        search.selected = 0;
    } else {
        if down {
            search.selected = (search.selected + 1) % count;
        }
        if up {
            search.selected = (search.selected + count - 1) % count;
        }
        search.selected = search.selected.min(count - 1);
    }
    let keyboard = down || up;
    let mut chosen = enter
        .then(|| results.get(search.selected).map(|s| s.id))
        .flatten();

    let area = Modal::default_area(Id::unique("search-modal"))
        .anchor(Align2::CENTER_TOP, vec2(0.0, 84.0 + 10.0 * (1.0 - t)));
    let modal = Modal::new(Id::unique("search-modal"))
        .area(area)
        .frame(popup_frame().inner_margin(Margin::ZERO).corner_radius(14))
        .backdrop_color(Color32::from_black_alpha((110.0 * t) as u8))
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            ui.set_width(WIDTH);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            input(ui, search);
            widgets::divider(ui, 0.0);
            if let Some(id) = list(
                ui,
                cx.time,
                cx.state.reduce_motion,
                search,
                &results,
                keyboard,
            ) {
                chosen = Some(id);
            }
            widgets::divider(ui, 0.0);
            footer(ui);
        });
    if let Some(id) = chosen {
        cx.act(Action::OpenSession(id));
        cx.state.search.open = false;
    } else if modal.should_close() {
        cx.state.search.open = false;
    }
}

fn input(ui: &mut Ui, search: &mut SearchState) {
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, 56.0), Sense::hover());
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 26.0, rect.center().y),
            Vec2::splat(18.0),
        ),
        Icon::Search,
        color::MUTED,
    );
    let field = Rect::from_min_max(
        Pos2::new(rect.left() + 48.0, rect.center().y - 11.0),
        Pos2::new(rect.right() - 70.0, rect.center().y + 11.0),
    );
    let resp = ui.put(
        field,
        TextEdit::singleline(&mut search.query)
            .id(Id::unique("search-input"))
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(RichText::new("Search sessions").color(color::MUTED))
            .font(theme::sans(15.5))
            .text_color(color::TEXT)
            .desired_width(field.width()),
    );
    if search.focus {
        resp.request_focus();
        search.focus = false;
    }
    if resp.changed() {
        search.selected = 0;
    }
    let key = Rect::from_center_size(
        Pos2::new(rect.right() - 38.0, rect.center().y),
        vec2(36.0, 22.0),
    );
    let p = ui.painter();
    p.rect_stroke(
        key,
        6,
        Stroke::new(1.0, color::INPUT_BORDER),
        StrokeKind::Inside,
    );
    p.text(
        key.center(),
        Align2::CENTER_CENTER,
        "esc",
        theme::mono(11.5),
        color::MUTED,
    );
}

fn list(
    ui: &mut Ui,
    time: f64,
    reduce: bool,
    search: &mut SearchState,
    results: &[&SessionSummary],
    keyboard: bool,
) -> Option<common::SessionId> {
    let mut chosen = None;
    Frame::new()
        .inner_margin(Margin::symmetric(6, 6))
        .show(ui, |ui| {
            ui.set_width(WIDTH - 12.0);
            if results.is_empty() {
                let (rect, _) = ui.allocate_exact_size(vec2(WIDTH - 12.0, 84.0), Sense::hover());
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    format!("No sessions match “{}”", search.query.trim()),
                    theme::sans(14.0),
                    color::MUTED,
                );
                return;
            }
            if search.query.trim().is_empty() {
                let (rect, _) = ui.allocate_exact_size(vec2(WIDTH - 12.0, 28.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(rect.left() + 12.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    "recent",
                    theme::mono(11.5),
                    color::MUTED,
                );
            }
            let moved = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
            ScrollArea::vertical()
                .id_salt("search-results")
                .max_height(ROW * VISIBLE_ROWS)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, s) in results.iter().enumerate() {
                        let resp = row(ui, time, reduce, s, &search.query, i == search.selected);
                        if resp.hovered() && moved {
                            search.selected = i;
                        }
                        if keyboard && i == search.selected {
                            resp.scroll_to_me(None);
                        }
                        if resp.clicked() {
                            chosen = Some(s.id);
                        }
                    }
                });
        });
    chosen
}

fn row(
    ui: &mut Ui,
    time: f64,
    reduce: bool,
    s: &SessionSummary,
    query: &str,
    selected: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &s.title));
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 9, color::SELECTED);
    }
    let cy = rect.center().y;
    let icon = match s.kind {
        SessionKind::Chat => Icon::Chat,
        SessionKind::Code => Icon::Code,
    };
    icons::paint(
        p,
        Rect::from_center_size(Pos2::new(rect.left() + 20.0, cy), Vec2::splat(16.0)),
        icon,
        if selected {
            color::ACCENT_TEXT
        } else {
            color::MUTED
        },
    );
    let group = s.group_label();
    let note = p.layout_no_wrap(group, theme::mono(12.0), color::MUTED);
    let note_w = note.size().x;
    p.galley(
        Pos2::new(rect.right() - 14.0 - note_w, cy - note.size().y / 2.0),
        note,
        color::MUTED,
    );
    let mut right = rect.right() - 14.0 - note_w - 14.0;
    if is_busy(s.activity) {
        widgets::spinner(p, Pos2::new(right - 6.0, cy), 5.5, time, reduce);
        right -= 22.0;
    } else if s.activity == Activity::NeedsInput {
        p.circle_filled(Pos2::new(right - 4.0, cy), 3.5, color::YELLOW);
        right -= 18.0;
    }
    let left = rect.left() + 40.0;
    let job = highlighted(&s.title, query, right - left);
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        Pos2::new(left, cy - galley.size().y / 2.0),
        galley,
        color::TEXT,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn footer(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, 38.0), Sense::hover());
    let p = ui.painter();
    let mut x = rect.left() + 16.0;
    let cy = rect.center().y;
    for (keys, what) in [
        (&["↑", "↓"][..], "to move"),
        (&["enter"], "to open"),
        (&["esc"], "to close"),
    ] {
        for key in keys {
            let g = p.layout_no_wrap((*key).to_owned(), theme::mono(11.0), color::SECONDARY);
            let cap = Rect::from_min_size(
                Pos2::new(x, cy - 10.0),
                vec2((g.size().x + 10.0).max(20.0), 20.0),
            );
            p.rect_filled(cap, 5, color::SELECTED);
            p.galley(cap.center() - g.size() / 2.0, g, color::SECONDARY);
            x = cap.right() + 4.0;
        }
        let g = p.layout_no_wrap(what.to_owned(), theme::sans(12.0), color::MUTED);
        let w = g.size().x;
        p.galley(Pos2::new(x + 2.0, cy - g.size().y / 2.0), g, color::MUTED);
        x += w + 20.0;
    }
}

fn highlighted(title: &str, query: &str, max_width: f32) -> LayoutJob {
    let marks = marks(title, query);
    let mut job = LayoutJob::default();
    job.wrap.max_width = max_width.max(40.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let mut at = 0;
    while at < title.len() {
        let on = marks[at];
        let mut end = at;
        while end < title.len() && marks[end] == on {
            end += 1;
        }
        while !title.is_char_boundary(end) {
            end += 1;
        }
        job.append(
            &title[at..end],
            0.0,
            TextFormat {
                font_id: theme::sans(14.5),
                color: if on { color::ACCENT_TEXT } else { color::TEXT },
                ..Default::default()
            },
        );
        at = end;
    }
    job
}

fn marks(title: &str, query: &str) -> Vec<bool> {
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
