pub(super) mod drafts;
pub(super) mod greeting;
pub(super) mod reply;
pub mod suggestions;
#[cfg(test)]
mod tests;

use std::path::Path;

use common::{
    AgentInfo, AgentModels, Choice, FolderAccess, FolderInfo, Repository, Workspace, in_a_name,
    is_picture,
};

use crate::state::composer::suggestions::SuggestionList;

const RECENT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Workspace,
    Preview,
    Files,
    Images,
    Folder,
    Theme,
    Background,
    Mascot,
    MascotFolder,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FolderAnswer {
    Settled,
    NeedsTrust(Workspace),
    Missing,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    pub text: String,
    pub pictures: Vec<String>,
}

#[derive(Default)]
pub struct ComposerState {
    pub text: String,
    pub usual: Choice,
    pub agents: AgentModels,
    pub workspace: Option<Workspace>,
    pub opening: Option<Workspace>,
    pub branches: Vec<String>,
    pub recent: Vec<String>,
    pub attachments: Vec<String>,
    pub suggestions: SuggestionList,
}

impl ComposerState {
    fn open_folder(&mut self, workspace: Workspace) {
        self.recent.retain(|f| *f != workspace.folder);
        self.recent.insert(0, workspace.folder.clone());
        self.recent.truncate(RECENT);
        self.branches = workspace.branch.iter().cloned().collect();
        self.workspace = Some(workspace);
    }

    pub fn leave_folder(&mut self) {
        self.workspace = None;
        self.branches.clear();
    }

    pub fn forget_folder(&mut self, folder: &str) {
        self.recent.retain(|known| known != folder);
        if self.workspace.as_ref().is_some_and(|w| w.folder == folder) {
            self.leave_folder();
        }
    }

    pub fn hear_about(&mut self, info: FolderInfo) -> FolderAnswer {
        let Some(wanted) = self.opening.take_if(|w| w.folder == info.path) else {
            self.learn(&info.path, info.repository);
            return FolderAnswer::Settled;
        };
        match info.access {
            FolderAccess::Trusted => {
                self.open_folder(wanted);
                self.learn(&info.path, info.repository);
                FolderAnswer::Settled
            }
            FolderAccess::Untrusted => FolderAnswer::NeedsTrust(wanted),
            FolderAccess::Missing => {
                self.recent.retain(|folder| *folder != info.path);
                FolderAnswer::Missing
            }
        }
    }

    fn learn(&mut self, folder: &str, repository: Option<Repository>) {
        let Some(workspace) = self.workspace.as_mut().filter(|w| w.folder == folder) else {
            return;
        };
        let (branch, branches) = repository.map_or((None, Vec::new()), |r| (r.branch, r.branches));
        self.branches = branches;
        workspace.branch = branch;
    }

    pub fn remember(&mut self, folders: &[String]) {
        self.recent = folders.iter().take(RECENT).cloned().collect();
    }

    pub fn name_agent(&mut self, name: &str, known: &[AgentInfo]) {
        let mut place = self.suggestions.place.clone();
        let Some(after) = self.text.get(place.end..) else {
            return;
        };
        let rest = after.find(|c| !in_a_name(c)).unwrap_or(after.len());
        let word = self.text[place.start + 1..place.end + rest].to_lowercase();
        let mut names = known.iter().map(|agent| agent.kind.name().to_lowercase());
        if names.any(|name| name.contains(&word)) {
            place.end += rest;
        }
        let spaced = self.text[place.end..].starts_with(' ');
        let written = format!("@{name}{}", if spaced { "" } else { " " });
        let end = place.start + written.len() + usize::from(spaced);
        self.text.replace_range(place, &written);
        self.suggestions.cursor = Some(self.text[..end].chars().count());
    }

    pub fn write(&mut self, text: &str) {
        let before = self.text.trim_end();
        self.text = if before.is_empty() {
            text.to_owned()
        } else {
            format!("{before}\n{text}")
        };
        self.suggestions.cursor = Some(self.text.chars().count());
    }

    pub fn write_command(&mut self, command: &str) {
        if !self.text.starts_with(command) {
            self.text.insert_str(0, command);
        }
        self.suggestions.cursor = Some(self.text.chars().count());
    }

    pub fn attach(&mut self, path: String) {
        if !self.attachments.contains(&path) {
            self.attachments.push(path);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.attachments.is_empty()
    }

    pub fn shows_pictures(&self) -> bool {
        self.attachments
            .iter()
            .any(|path| is_picture(path.as_ref()))
    }

    pub fn take_back(&mut self, written: Written) {
        self.suggestions.cursor = Some(written.text.chars().count());
        for picture in written.pictures {
            self.attach(picture);
        }
        let draft = std::mem::replace(&mut self.text, written.text);
        if !draft.trim().is_empty() {
            self.text += &format!("\n{draft}");
        }
    }

    pub fn take_message(&mut self, folder: Option<&str>) -> Option<Written> {
        if self.is_empty() {
            return None;
        }
        let text = std::mem::take(&mut self.text);
        let attached = std::mem::take(&mut self.attachments).into_iter();
        let (pictures, files): (Vec<_>, Vec<_>) =
            attached.partition(|path| is_picture(path.as_ref()));
        let mentions: Vec<String> = files.iter().map(|path| mention(path, folder)).collect();
        let text = format!("{}\n\n{}", text.trim(), mentions.join(" "));
        Some(Written {
            text: text.trim().to_owned(),
            pictures,
        })
    }
}

fn mention(path: &str, folder: Option<&str>) -> String {
    let inside = folder.and_then(|f| Path::new(path).strip_prefix(f).ok());
    let shown = inside
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new(path))
        .to_string_lossy()
        .replace('\\', "/");
    if shown.contains(char::is_whitespace) {
        format!("@\"{shown}\"")
    } else {
        format!("@{shown}")
    }
}
