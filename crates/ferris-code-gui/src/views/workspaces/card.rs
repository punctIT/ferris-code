use eframe::egui::{Align, Frame, Id, Layout, Margin, Stroke, Ui, vec2};

use common::{Activity, FolderAccess, SessionSummary, Workspace, WorkspaceInfo};

use crate::state::{Action, Dialog};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::frame::sidebar::session_row::session_row;
use crate::views::workspaces::{head, menu};

const SHOWN: usize = 5;
const INSET: i8 = 8;
const UNDER_THE_NAME: i8 = 34;
const MORE: f32 = 32.0;

pub(super) struct Card<'a> {
    pub info: &'a WorkspaceInfo,
    pub sessions: Vec<&'a SessionSummary>,
}

impl Card<'_> {
    pub fn show(&self, ui: &mut Ui, cx: &mut ViewContext<'_>) {
        let id = self.id();
        let shown = cx.state.unfolded.get(&self.info.folder).copied();
        let open = shown.is_some() && !self.sessions.is_empty();
        let still = cx.state.reduce_motion;
        let openness = motion::unfolded(ui.ctx(), id.with("open"), open, still);
        Frame::new()
            .fill(color::sidebar())
            .stroke(Stroke::new(1.0, color::border()))
            .corner_radius(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let head = head::show(ui, cx, self, open);
                menu::on_right_click(&head, cx, self);
                if head.clicked() {
                    self.toggle(cx, open);
                }
                widgets::fold(ui, id.with("sessions"), openness, |ui| {
                    self.list(ui, cx, shown.unwrap_or(SHOWN));
                });
            });
    }

    fn list(&self, ui: &mut Ui, cx: &mut ViewContext<'_>, shown: usize) {
        let around = Margin {
            left: UNDER_THE_NAME,
            top: 0,
            ..Margin::same(INSET)
        };
        Frame::new().inner_margin(around).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for session in self.sessions.iter().take(shown) {
                ui.push_id(session.id.0, |ui| session_row(ui, cx, session, false));
            }
            let all = self.sessions.len();
            if all > shown {
                let room = vec2(ui.available_width(), MORE);
                let row = Layout::left_to_right(Align::Center);
                ui.allocate_ui_with_layout(room, row, |ui| {
                    ui.add_space(14.0);
                    let text = format!("Show all {all}");
                    let font = theme::sans(13.0);
                    let more = widgets::text_button(ui, &text, font, color::muted(), &text);
                    if more.clicked() {
                        cx.state.unfolded.insert(self.info.folder.clone(), all);
                    }
                });
            }
        });
    }

    fn toggle(&self, cx: &mut ViewContext<'_>, open: bool) {
        if open {
            cx.state.unfolded.remove(&self.info.folder);
        } else if self.sessions.is_empty() {
            if self.info.access != FolderAccess::Missing {
                cx.act(self.start());
            }
        } else {
            cx.state.unfolded.insert(self.info.folder.clone(), SHOWN);
        }
    }

    pub fn id(&self) -> Id {
        Id::unique(("workspace", &self.info.folder))
    }

    pub fn workspace(&self) -> Workspace {
        Workspace {
            folder: self.info.folder.clone(),
            branch: None,
        }
    }

    pub fn start(&self) -> Action {
        Action::NewSessionIn(Some(self.workspace()))
    }

    pub fn remove(&self) -> Action {
        let folder = self.info.folder.clone();
        let sessions: Vec<_> = self.sessions.iter().map(|session| session.id).collect();
        if sessions.is_empty() {
            return Action::RemoveWorkspace { folder, sessions };
        }
        let at_work = |session: &&&SessionSummary| {
            session.activity.is_busy() || session.activity == Activity::NeedsInput
        };
        Action::Ask(Dialog::RemoveWorkspace {
            name: self.workspace().short_name(),
            at_work: self.sessions.iter().filter(at_work).count(),
            folder,
            sessions,
        })
    }
}

#[cfg(test)]
mod tests {
    use common::{SessionId, SessionKind};

    use super::*;

    #[test]
    fn it_asks_before_sessions_are_lost() {
        let info = WorkspaceInfo {
            folder: "C:/work/lab".into(),
            access: FolderAccess::Trusted,
            is_listed: true,
            branch: None,
            used: None,
            sessions: vec![SessionId(1), SessionId(2)],
        };
        let session = |id, activity| SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Code,
            title: "a".into(),
            pinned: false,
            activity,
            workspace: None,
            parent: None,
            aside: false,
            choice: None,
        };
        let known = [session(1, Activity::Working), session(2, Activity::Done)];
        let remove = |sessions| {
            let info = &info;
            Card { info, sessions }.remove()
        };
        let asked = remove(known.iter().collect());
        let Action::Ask(Dialog::RemoveWorkspace {
            name,
            sessions,
            at_work,
            ..
        }) = asked
        else {
            panic!("it asks first");
        };
        assert_eq!((name.as_str(), at_work), ("lab/", 1));
        assert_eq!(sessions, [SessionId(1), SessionId(2)]);
        assert!(matches!(
            remove(Vec::new()),
            Action::RemoveWorkspace { sessions, .. } if sessions.is_empty()
        ));
    }
}
