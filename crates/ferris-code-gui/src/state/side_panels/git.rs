use std::collections::HashSet;

use common::{GitDone, GitState, GitWork};

#[derive(Default)]
pub struct GitDesk {
    pub message: String,
    pub left_out: HashSet<String>,
    pub new_branch: String,
    pub working: Option<GitWork>,
    pub told: Option<Result<String, String>>,
}

impl GitDesk {
    pub fn is_chosen(&self, path: &str) -> bool {
        !self.left_out.contains(path)
    }

    pub fn choose(&mut self, path: &str, chosen: bool) {
        if chosen {
            self.left_out.remove(path);
        } else {
            self.left_out.insert(path.to_owned());
        }
    }

    pub fn chosen(&self, state: &GitState) -> Vec<String> {
        let paths = state.files.iter().map(|file| &file.path);
        paths.filter(|path| self.is_chosen(path)).cloned().collect()
    }

    pub fn commit(&self, state: &GitState) -> Option<GitWork> {
        let message = self.message.trim();
        let paths = self.chosen(state);
        let ready = self.working.is_none() && !message.is_empty() && !paths.is_empty();
        ready.then(|| GitWork::Commit {
            message: message.to_owned(),
            paths,
        })
    }

    pub fn begin(&mut self, work: GitWork) {
        self.told = None;
        self.working = Some(work);
    }

    pub fn hear(&mut self, done: Result<GitDone, String>) -> Option<String> {
        let work = self.working.take();
        let (told, page) = match done {
            Ok(GitDone::Told(told)) => (Ok(told), None),
            Ok(GitDone::OpenPage(page)) => (Ok("Opened in your browser.".into()), Some(page)),
            Err(problem) => (Err(problem), None),
        };
        if told.is_ok() {
            match work {
                Some(GitWork::Commit { .. }) => {
                    self.message.clear();
                    self.left_out.clear();
                }
                Some(GitWork::StartBranch(_)) => self.new_branch.clear(),
                _ => {}
            }
        }
        self.told = Some(told);
        page
    }

    pub fn doing(&self) -> Option<&'static str> {
        self.working.as_ref().map(|work| match work {
            GitWork::Commit { .. } => "Committing…",
            GitWork::StartBranch(_) => "Making the branch…",
            GitWork::SwitchTo(_) => "Switching…",
            GitWork::Push | GitWork::OpenPullRequest => "Pushing…",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{GitChange, GitFile};

    fn state(paths: &[&str]) -> GitState {
        let file = |path: &&str| GitFile {
            path: (*path).to_owned(),
            change: GitChange::Edited,
            added: 1,
            removed: 0,
        };
        GitState {
            files: paths.iter().map(file).collect(),
            ..GitState::default()
        }
    }

    #[test]
    fn a_commit_takes_what_is_chosen_and_clears_the_desk() {
        let state = state(&["a", "b"]);
        let mut desk = GitDesk::default();
        assert_eq!(desk.commit(&state), None);
        desk.message = " Fix ".into();
        desk.choose("a", false);
        let work = desk.commit(&state).unwrap();
        let expected = GitWork::Commit {
            message: "Fix".into(),
            paths: vec!["b".into()],
        };
        assert_eq!(work, expected);
        desk.begin(work.clone());
        assert_eq!(desk.commit(&state), None);
        assert_eq!(desk.hear(Err("no".into())), None);
        assert_eq!(desk.message, " Fix ");
        desk.begin(work);
        desk.hear(Ok(GitDone::Told("done".into())));
        assert!(desk.message.is_empty() && desk.is_chosen("a"));
        assert_eq!(desk.told, Some(Ok("done".into())));
    }
}
