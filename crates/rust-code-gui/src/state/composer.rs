use std::path::Path;

use common::{PermissionMode, Repository, Workspace};

const RECENT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Workspace,
    Files,
    Images,
    Folder,
}

#[derive(Default)]
pub struct ComposerState {
    pub text: String,
    pub model: String,
    pub mode: PermissionMode,
    pub workspace: Option<Workspace>,
    pub branches: Vec<String>,
    pub recent: Vec<String>,
    pub attachments: Vec<String>,
}

impl ComposerState {
    pub fn open_folder(&mut self, workspace: Workspace) {
        self.recent.retain(|f| *f != workspace.folder);
        self.recent.insert(0, workspace.folder.clone());
        self.recent.truncate(RECENT);
        self.branches = workspace.branch.iter().cloned().collect();
        self.workspace = Some(workspace);
    }

    pub fn learn(&mut self, folder: &str, repository: Option<Repository>) {
        let Some(workspace) = self.workspace.as_mut().filter(|w| w.folder == folder) else {
            return;
        };
        let (branch, branches) = repository.map_or((None, Vec::new()), |r| (r.branch, r.branches));
        self.branches = branches;
        if !workspace
            .branch
            .as_ref()
            .is_some_and(|b| self.branches.contains(b))
        {
            workspace.branch = branch;
        }
    }

    pub fn remember(&mut self, folders: &[String]) {
        self.recent = folders.iter().take(RECENT).cloned().collect();
    }

    pub fn attach(&mut self, path: String) {
        if !self.attachments.contains(&path) {
            self.attachments.push(path);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.attachments.is_empty()
    }

    pub fn take_message(&mut self, folder: Option<&str>) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let text = std::mem::take(&mut self.text);
        let mentions: Vec<String> = std::mem::take(&mut self.attachments)
            .iter()
            .map(|path| mention(path, folder))
            .collect();
        let message = format!("{}\n\n{}", text.trim(), mentions.join(" "));
        Some(message.trim().to_owned())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachments_become_mentions() {
        let mut composer = ComposerState {
            text: "  Explain these  ".into(),
            ..Default::default()
        };
        composer.attach("/work/app/src/main.rs".into());
        composer.attach("/work/app/src/main.rs".into());
        composer.attach("/home/me/my notes.txt".into());
        assert_eq!(
            composer.take_message(Some("/work/app")).as_deref(),
            Some("Explain these\n\n@src/main.rs @\"/home/me/my notes.txt\"")
        );
        assert!(composer.is_empty());
        assert_eq!(composer.take_message(None), None);
    }

    #[test]
    fn a_message_can_be_only_files() {
        let mut composer = ComposerState::default();
        composer.attach("/a.rs".into());
        assert_eq!(composer.take_message(None).as_deref(), Some("@/a.rs"));
    }

    #[test]
    fn recent_folders_are_unique_and_newest_first() {
        let mut composer = ComposerState::default();
        for folder in ["/a", "/b", "/c", "/a", "/d", "/e", "/f"] {
            let workspace = Workspace {
                folder: folder.into(),
                branch: None,
            };
            composer.open_folder(workspace);
        }
        assert_eq!(composer.recent, ["/f", "/e", "/d", "/a", "/c"]);
        assert_eq!(composer.workspace.unwrap().folder, "/f");
    }

    #[test]
    fn branches_belong_to_the_folder_that_was_asked_about() {
        let repository = |branch: &str| {
            Some(Repository {
                root: "/a".into(),
                branch: Some(branch.into()),
                branches: vec!["main".into(), "dev".into()],
            })
        };
        let mut composer = ComposerState::default();
        composer.open_folder(Workspace {
            folder: "/a".into(),
            branch: None,
        });
        composer.learn("/b", repository("dev"));
        assert!(composer.branches.is_empty());
        composer.learn("/a", repository("dev"));
        assert_eq!(
            composer.workspace.as_ref().unwrap().branch.as_deref(),
            Some("dev")
        );
        composer.workspace.as_mut().unwrap().branch = Some("main".into());
        composer.learn("/a", repository("dev"));
        assert_eq!(
            composer.workspace.as_ref().unwrap().branch.as_deref(),
            Some("main")
        );
        composer.learn("/a", None);
        assert_eq!(composer.workspace.unwrap().branch, None);
    }
}
