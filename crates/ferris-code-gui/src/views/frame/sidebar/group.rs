use eframe::egui::{
    CursorIcon, Id, Pos2, Rect, Response, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
};

use common::{Activity, SessionSummary, Workspace};

use crate::state::{Action, Dialog};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

const HEIGHT: f32 = 30.0;
const BUTTON: f32 = 24.0;

pub(super) struct Group<'a> {
    label: String,
    folder: Option<&'a str>,
    is_pinned: bool,
    pinned_stay: bool,
    pub sessions: Vec<&'a SessionSummary>,
}

fn folder_of(session: &SessionSummary) -> Option<&str> {
    let at = session.workspace.as_ref()?;
    Some(at.folder.as_str())
}

pub(super) fn groups<'a>(list: impl Iterator<Item = &'a SessionSummary>) -> Vec<Group<'a>> {
    let mut out: Vec<Group<'_>> = Vec::new();
    for session in list {
        let folder = folder_of(session).filter(|_| !session.pinned);
        let is_its =
            |group: &&mut Group<'_>| (group.is_pinned, group.folder) == (session.pinned, folder);
        match out.iter_mut().find(is_its) {
            Some(group) => group.sessions.push(session),
            None => out.push(Group {
                label: session.group_label(),
                folder,
                is_pinned: session.pinned,
                pinned_stay: false,
                sessions: vec![session],
            }),
        }
    }
    out.sort_by_key(|group| !group.is_pinned);
    if let [pinned, others @ ..] = &mut out[..]
        && pinned.is_pinned
    {
        for group in others {
            let mut pinned = pinned.sessions.iter();
            group.pinned_stay = pinned.any(|session| folder_of(session) == group.folder);
        }
    }
    out
}

impl Group<'_> {
    pub fn key(&self) -> &str {
        self.folder.unwrap_or(&self.label)
    }

    fn delete(&self) -> Dialog {
        let at_work = |session: &&&SessionSummary| {
            session.activity.is_busy() || session.activity == Activity::NeedsInput
        };
        Dialog::DeleteGroup {
            name: self.label.clone(),
            sessions: self.sessions.iter().map(|session| session.id).collect(),
            at_work: self.sessions.iter().filter(at_work).count(),
            pinned_stay: self.pinned_stay,
        }
    }
}

pub(super) fn header(ui: &mut Ui, cx: &mut ViewContext<'_>, group: &Group<'_>, collapsed: bool) {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, row) = ui.allocate_exact_size(size, Sense::hover());
    let mut right = rect.right() - 4.0;
    if !group.is_pinned {
        let salt = Id::unique(("group", group.key()));
        let mut button = |ui: &mut Ui, icon, label: &'static str| {
            let middle = pos2(right - BUTTON / 2.0, rect.center().y);
            let area = Rect::from_center_size(middle, Vec2::splat(BUTTON));
            right = area.left() - 2.0;
            let place = UiBuilder::new().id_salt((salt, label)).max_rect(area);
            let button = IconButton::new(icon, label).size(BUTTON, 14.0);
            ui.new_child(place).add(button).clicked()
        };
        if button(ui, Icon::Plus, "New session here") {
            let folder = group.folder.map(|folder| Workspace {
                folder: folder.to_owned(),
                branch: None,
            });
            cx.act(Action::NewSessionIn(folder));
        }
        if row.contains_pointer() && button(ui, Icon::Trash, "Delete all of these…") {
            cx.act(Action::Ask(group.delete()));
        }
    }
    let name = Rect::from_min_max(rect.min, pos2(right, rect.bottom()));
    let mut name = title(ui, name, group, collapsed);
    if let Some(folder) = group.folder {
        name = name.on_hover_text(folder);
    }
    if name.clicked() {
        cx.act(Action::ToggleGroup(group.key().to_owned()));
    }
}

fn title(ui: &Ui, room: Rect, group: &Group<'_>, collapsed: bool) -> Response {
    let most = room.width() - 10.0 - 5.0 - 11.0 - 10.0;
    let p = ui.painter();
    let font = theme::mono(12.0);
    let galley = widgets::truncated(p, &group.label, font, color::muted(), most);
    let text = Pos2::new(room.left() + 10.0, room.center().y - galley.size().y / 2.0);
    let end = text.x + galley.size().x;
    let area = room.with_max_x(end + 26.0);
    let name = ui.interact(
        area,
        Id::unique(("group-name", group.key())),
        Sense::click(),
    );
    name.widget_info(|| WidgetInfo::labeled(Role::DisclosureTriangle, true, &group.label));
    let tint = if name.hovered() {
        color::secondary()
    } else {
        color::muted()
    };
    p.galley_with_override_text_color(text, galley, tint);
    let chevron = if collapsed {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let middle = Pos2::new(end + 10.5, room.center().y);
    let place = Rect::from_center_size(middle, Vec2::splat(11.0));
    icons::paint(p, place, chevron, tint);
    name.on_hover_cursor(CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use common::{SessionId, SessionKind};

    use super::*;

    fn session(id: u64, pinned: bool, folder: Option<&str>) -> SessionSummary {
        SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Code,
            title: "a".into(),
            pinned,
            activity: Activity::Idle,
            workspace: folder.map(|folder| Workspace {
                folder: folder.into(),
                branch: None,
            }),
            parent: None,
            aside: false,
            choice: None,
        }
    }

    #[test]
    fn pinned_first_then_by_folder() {
        let list = [
            session(1, false, Some("~/p/ferris-code")),
            session(2, true, Some("~/p/ferris-code")),
            session(3, false, Some("~/p/playground")),
            session(4, false, Some("~/p/ferris-code")),
            session(5, false, None),
        ];
        let groups = groups(list.iter());
        let labels: Vec<&str> = groups.iter().map(|group| group.label.as_str()).collect();
        assert_eq!(labels, ["pinned", "ferris-code/", "playground/", "recents"]);
        assert_eq!(groups[1].sessions.len(), 2);
        let stay: Vec<bool> = groups.iter().map(|group| group.pinned_stay).collect();
        assert_eq!(stay, [false, true, false, false]);
    }

    #[test]
    fn folders_of_the_same_name_stay_apart() {
        let mut list = [
            session(1, false, Some("C:/one/lab")),
            session(2, false, Some("C:/two/lab")),
            session(3, false, Some("C:/one/lab")),
        ];
        list[2].activity = Activity::NeedsInput;
        let groups = groups(list.iter());
        assert_eq!(groups.len(), 2);
        assert_eq!(
            (groups[0].key(), groups[1].key()),
            ("C:/one/lab", "C:/two/lab")
        );
        let Dialog::DeleteGroup {
            sessions, at_work, ..
        } = groups[0].delete()
        else {
            panic!("it asks about the group");
        };
        assert_eq!((sessions, at_work), (vec![SessionId(1), SessionId(3)], 1));
    }
}
