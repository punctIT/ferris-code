use std::path::Path;

use eframe::egui::{Popup, RectAlign, Ui};

use common::Workspace;

use crate::state::{Action, Pick};
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

const MOST_FOLDERS: usize = 6;

pub(super) struct Chip<'a> {
    pub workspace: &'a Workspace,
    pub fixed: bool,
    pub place: RectAlign,
    pub max_width: f32,
}

impl Chip<'_> {
    pub(super) fn folder(&self, ui: &mut Ui, cx: &mut ViewContext<'_>) {
        let id = ui.make_persistent_id("folder-menu");
        let open = Popup::is_id_open(ui.ctx(), id);
        let path = tidy(&self.workspace.folder);
        let (name, label) = if path.is_empty() {
            ("choose a folder".to_owned(), "Choose a folder".to_owned())
        } else {
            (self.workspace.short_name(), format!("Folder: {path}"))
        };
        let button = widgets::chip(ui, Icon::Folder, &name, &label, open, self.max_width);
        widgets::dropdown(&button, id, self.place, 340.0, |ui| {
            if self.fixed {
                self.session_folder(ui, cx, &path);
            } else {
                self.choose_folder(ui, cx);
            }
        });
    }

    pub(super) fn branch(&self, ui: &mut Ui, cx: &mut ViewContext<'_>, name: &str) {
        let id = ui.make_persistent_id("branch-menu");
        let open = Popup::is_id_open(ui.ctx(), id);
        let label = format!("Branch: {name}");
        let button = widgets::chip(ui, Icon::Branch, name, &label, open, self.max_width);
        if button.clicked() && !self.fixed {
            cx.act(Action::RefreshBranches);
        }
        widgets::dropdown(&button, id, self.place, 280.0, |ui| {
            if self.fixed {
                if widgets::menu_item(ui, "Copy branch name", None).clicked() {
                    cx.act(Action::Copy(name.to_owned()));
                    ui.close();
                }
            } else {
                choose_branch(ui, cx, name);
            }
        });
    }

    fn choose_folder(&self, ui: &mut Ui, cx: &mut ViewContext<'_>) {
        let recent = recent(cx);
        if !recent.is_empty() {
            widgets::menu_label(ui, "recent folders");
        }
        for workspace in recent {
            let current = workspace.folder == self.workspace.folder;
            let row = MenuRow::new(workspace.short_name().trim_end_matches('/'))
                .icon(Icon::Folder, color::secondary())
                .detail(&tidy(&workspace.folder))
                .selected(current)
                .show(ui);
            if row.clicked() {
                if !current {
                    cx.act(Action::OpenFolder(workspace));
                }
                ui.close();
            }
        }
        if ui.min_rect().height() > 0.0 {
            widgets::menu_divider(ui);
        }
        let browse = MenuRow::new("Open folder…").icon(Icon::Plus, color::accent_text());
        if browse.show(ui).clicked() {
            cx.act(Action::Browse(Pick::Workspace));
            ui.close();
        }
        if !self.workspace.folder.is_empty() {
            let none = MenuRow::new("No folder").icon(Icon::Close, color::secondary());
            if none.show(ui).clicked() {
                cx.act(Action::LeaveFolder);
                ui.close();
            }
        }
    }

    fn session_folder(&self, ui: &mut Ui, cx: &mut ViewContext<'_>, path: &str) {
        let again = MenuRow::new("New session here").icon(Icon::Plus, color::accent_text());
        if again.show(ui).clicked() {
            cx.act(Action::OpenFolder(self.workspace.clone()));
            cx.act(Action::NewSession);
            ui.close();
        }
        let copy = MenuRow::new("Copy path")
            .icon(Icon::Copy, color::secondary())
            .detail(path);
        if copy.show(ui).clicked() {
            cx.act(Action::Copy(self.workspace.folder.clone()));
            ui.close();
        }
    }
}

fn choose_branch(ui: &mut Ui, cx: &mut ViewContext<'_>, current: &str) {
    widgets::menu_label(ui, "start from branch");
    let branches = &cx.state.composer.branches;
    widgets::menu_list(ui, |ui| {
        for branch in branches {
            let row = MenuRow::new(branch)
                .icon(Icon::Branch, color::secondary())
                .selected(branch == current)
                .show(ui);
            if row.clicked() {
                cx.actions.push(Action::SelectBranch(branch.clone()));
                ui.close();
            }
        }
    });
}

fn recent(cx: &ViewContext<'_>) -> Vec<Workspace> {
    let composer = &cx.state.composer;
    let picked = composer.recent.iter().map(|folder| Workspace {
        folder: folder.clone(),
        branch: None,
    });
    let used = cx.store.sessions.iter().filter_map(|s| s.workspace.clone());
    let mut found: Vec<Workspace> = Vec::new();
    for workspace in (composer.workspace.clone().into_iter())
        .chain(picked)
        .chain(used)
    {
        if !found.iter().any(|w| w.folder == workspace.folder) {
            found.push(workspace);
        }
    }
    found.truncate(MOST_FOLDERS);
    found
}

fn tidy(folder: &str) -> String {
    let home = std::env::home_dir().unwrap_or_default();
    shorten(folder, &home)
}

fn shorten(folder: &str, home: &Path) -> String {
    match Path::new(folder).strip_prefix(home) {
        Ok(rest) if !home.as_os_str().is_empty() => {
            format!("~/{}", rest.to_string_lossy().replace('\\', "/"))
        }
        _ => folder.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_at_home_are_shown_short() {
        let home = Path::new("/home/me");
        assert_eq!(shorten("/home/me/work/app", home), "~/work/app");
        assert_eq!(shorten("/srv/app", home), "/srv/app");
        assert_eq!(shorten("/srv/app", Path::new("")), "/srv/app");
    }
}
