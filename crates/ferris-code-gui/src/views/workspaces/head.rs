use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{
    Align2, CursorIcon, Popup, Rect, Response, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
};

use common::FolderAccess;

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::shared::content::files::tidy;
use crate::views::workspaces::card::Card;
use crate::views::workspaces::menu;

pub(super) const HEIGHT: f32 = 64.0;
const PAD: f32 = 16.0;
const FOLDER: f32 = 18.0;
const BUTTON: f32 = 30.0;
const LEAST_NAME: f32 = 120.0;
const DAY: u64 = 24 * 60 * 60;
const UNITS: [(u64, &str); 5] = [
    (365 * DAY, "y"),
    (30 * DAY, "mo"),
    (DAY, "d"),
    (60 * 60, "h"),
    (60, "min"),
];

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, card: &Card<'_>, open: bool) -> Response {
    let info = card.info;
    let is_there = info.access != FolderAccess::Missing;
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, head) = ui.allocate_exact_size(size, Sense::click());
    let name = card.workspace().short_name();
    let name = name.trim_end_matches('/');
    head.widget_info(|| WidgetInfo::selected(Role::DisclosureTriangle, true, open, name));
    let menu = card.id().with("menu");
    if head.hovered() || Popup::is_id_open(ui.ctx(), menu) {
        ui.painter().rect_filled(rect, 12, color::surface());
    }

    let mut right = rect.right() - 12.0;
    let mut place = |ui: &mut Ui, icon, label: &'static str| {
        let middle = pos2(right - BUTTON / 2.0, rect.center().y);
        let area = Rect::from_center_size(middle, Vec2::splat(BUTTON));
        right = area.left() - 2.0;
        let at = UiBuilder::new().id_salt((card.id(), label)).max_rect(area);
        ui.new_child(at)
            .add(IconButton::new(icon, label).size(BUTTON, 16.0))
    };
    let dots = place(ui, Icon::Dots, "Workspace options");
    menu::on_click(&dots, menu, cx, card);
    if is_there && place(ui, Icon::Plus, "New session here").clicked() {
        cx.act(card.start());
    }

    let p = ui.painter();
    let (first, second) = (rect.center().y - 11.0, rect.center().y + 11.0);
    let left = rect.left() + PAD + FOLDER + 14.0;
    let state = match info.access {
        FolderAccess::Trusted => None,
        FolderAccess::Untrusted => Some(("not trusted", color::yellow())),
        FolderAccess::Missing => Some(("not found", color::red())),
    };
    let news = card_news(card.sessions.len(), info.used.and_then(age));
    let (news, tint) = state.map_or((news.as_str(), color::muted()), |(text, tint)| (text, tint));
    if right - left > 2.0 * LEAST_NAME {
        let at = pos2(right - 8.0, rect.center().y);
        let drawn = p.text(at, Align2::RIGHT_CENTER, news, theme::sans(12.5), tint);
        right = drawn.left() - 16.0;
    }

    let folder = pos2(rect.left() + PAD + FOLDER / 2.0, rect.center().y);
    let folder = Rect::from_center_size(folder, Vec2::splat(FOLDER));
    let (bright, dim) = if is_there {
        (color::text(), color::secondary())
    } else {
        (color::disabled(), color::disabled())
    };
    icons::paint(p, folder, Icon::Folder, dim);
    let title = widgets::truncated(p, name, theme::medium(14.5), bright, right - left);
    let end = left + title.size().x;
    p.galley(pos2(left, first - title.size().y / 2.0), title, bright);
    let after = end + 12.0;
    if let Some(branch) = info.branch.as_ref().filter(|_| right - after > 60.0) {
        let mark = Rect::from_center_size(pos2(after + 6.0, first), Vec2::splat(12.0));
        icons::paint(p, mark, Icon::Branch, color::muted());
        let from = mark.right() + 5.0;
        let font = theme::mono(12.0);
        let branch = widgets::truncated(p, branch, font, color::muted(), right - from);
        let top = first - branch.size().y / 2.0;
        p.galley(pos2(from, top), branch, color::muted());
    }
    let path = tidy(&info.folder);
    let path = widgets::truncated(p, &path, theme::sans(12.5), color::muted(), right - left);
    let top = second - path.size().y / 2.0;
    p.galley(pos2(left, top), path, color::muted());
    head.on_hover_cursor(CursorIcon::PointingHand)
}

fn card_news(sessions: usize, age: Option<u64>) -> String {
    let count = match sessions {
        0 => return "no sessions".into(),
        1 => "1 session".to_owned(),
        n => format!("{n} sessions"),
    };
    match age {
        Some(age) => format!("{count} · {}", ago(age)),
        None => count,
    }
}

fn age(then: u64) -> Option<u64> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    Some(now.as_secs().saturating_sub(then))
}

fn ago(seconds: u64) -> String {
    let mut units = UNITS.into_iter();
    match units.find(|(size, _)| seconds >= *size) {
        Some((size, unit)) => format!("{} {unit} ago", seconds / size),
        None => "now".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_when_a_folder_was_last_used() {
        let said = [5, 60, 3599, 3600, DAY, 29 * DAY, 40 * DAY, 800 * DAY].map(ago);
        let expected = [
            "now",
            "1 min ago",
            "59 min ago",
            "1 h ago",
            "1 d ago",
            "29 d ago",
            "1 mo ago",
            "2 y ago",
        ];
        assert_eq!(said, expected);
        assert_eq!(card_news(0, Some(5)), "no sessions");
        assert_eq!(card_news(1, None), "1 session");
        assert_eq!(card_news(3, Some(7200)), "3 sessions · 2 h ago");
    }
}
