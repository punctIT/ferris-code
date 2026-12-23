pub(super) mod drafts;
pub(super) mod greeting;
pub mod suggestions;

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

#[cfg(test)]
mod tests {
    use common::{Abilities, Origin, SubagentKind};

    use super::*;
    use crate::state::composer::suggestions::Typed;

    fn only(text: &str) -> Written {
        Written {
            text: text.into(),
            pictures: Vec::new(),
        }
    }

    #[test]
    fn a_waiting_message_comes_back_before_the_draft() {
        let mut composer = ComposerState::default();
        composer.take_back(only("Be brief"));
        assert_eq!(composer.text, "Be brief");
        composer.take_back(Written {
            pictures: vec!["/shot.png".into()],
            ..only("In French")
        });
        assert!(composer.shows_pictures());
        assert_eq!(composer.text, "In French\nBe brief");
        assert_eq!(composer.suggestions.cursor, Some(9));
    }

    #[test]
    fn attachments_become_mentions() {
        let mut composer = ComposerState {
            text: "  Explain these  ".into(),
            ..Default::default()
        };
        composer.attach("/work/app/src/main.rs".into());
        composer.attach("/work/app/src/main.rs".into());
        composer.attach("/home/me/my notes.txt".into());
        composer.attach("/home/me/Shot.PNG".into());
        let expected = Written {
            pictures: vec!["/home/me/Shot.PNG".into()],
            ..only("Explain these\n\n@src/main.rs @\"/home/me/my notes.txt\"")
        };
        assert_eq!(composer.take_message(Some("/work/app")), Some(expected));
        assert!(composer.is_empty());
        assert_eq!(composer.take_message(None), None);
    }

    #[test]
    fn an_agent_is_named_where_the_cursor_is() {
        let known = ["explore", "reviewer"].map(|name| AgentInfo {
            kind: SubagentKind::Own(name.into()),
            description: String::new(),
            can: Abilities::default(),
            model: None,
            origin: Origin::Project,
            file: None,
        });
        for (before, cursor, after, then) in [
            ("@rev", 4, "@reviewer ", 10),
            ("Țap, ask @re now", 12, "Țap, ask @reviewer now", 19),
            ("@re\nnow", 1, "@reviewer \nnow", 10),
            ("ask @renow", 7, "ask @reviewer now", 14),
            ("@explore now", 2, "@reviewer now", 10),
        ] {
            let mut composer = ComposerState {
                text: before.into(),
                ..Default::default()
            };
            let typed = Typed::at(before, Some(cursor)).unwrap();
            composer.suggestions.follow(&typed, 1);
            composer.name_agent("reviewer", &known);
            assert_eq!(composer.text, after);
            assert_eq!(composer.suggestions.cursor, Some(then));
        }
    }

    #[test]
    fn a_message_can_be_only_files() {
        let mut composer = ComposerState::default();
        composer.attach("/a.rs".into());
        assert_eq!(composer.take_message(None), Some(only("@/a.rs")));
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
    fn a_folder_shows_up_only_once_it_is_trusted() {
        let info = |access| FolderInfo {
            path: "/new".into(),
            access,
            repository: None,
        };
        let new = Workspace {
            folder: "/new".into(),
            branch: None,
        };
        let mut composer = ComposerState {
            opening: Some(new.clone()),
            ..Default::default()
        };
        assert_eq!(
            composer.hear_about(info(FolderAccess::Untrusted)),
            FolderAnswer::NeedsTrust(new.clone())
        );
        assert_eq!(composer.workspace, None);
        assert!(composer.recent.is_empty());

        composer.opening = Some(new.clone());
        let answer = composer.hear_about(info(FolderAccess::Trusted));
        assert_eq!(answer, FolderAnswer::Settled);
        assert_eq!(composer.workspace, Some(new.clone()));

        composer.leave_folder();
        assert_eq!(composer.workspace, None);
        composer.hear_about(info(FolderAccess::Trusted));
        assert_eq!(composer.workspace, None);

        composer.opening = Some(new);
        let answer = composer.hear_about(info(FolderAccess::Missing));
        assert_eq!(answer, FolderAnswer::Missing);
        assert!(composer.recent.is_empty() && composer.workspace.is_none());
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
        composer.learn("/a", repository("main"));
        assert_eq!(
            composer.workspace.as_ref().unwrap().branch.as_deref(),
            Some("main")
        );
        composer.learn("/a", None);
        assert_eq!(composer.workspace.unwrap().branch, None);
    }
}
