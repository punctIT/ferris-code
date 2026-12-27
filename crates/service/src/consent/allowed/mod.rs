mod older_lists;
mod project_file;

#[cfg(test)]
mod tests;

use std::path::Path;

use agent::mcp::mark_of;

use crate::consent::PerFolder;
use crate::consent::allowed::older_lists::OlderLists;
use crate::consent::allowed::project_file::{Lists, ProjectFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Command,
    LockedCommand,
    OnlineCommand,
    Site,
    Tool,
}

pub struct Allowed {
    approved: PerFolder,
    older: OlderLists,
}

impl Kind {
    const ALL: [Self; 5] = [
        Self::Command,
        Self::LockedCommand,
        Self::OnlineCommand,
        Self::Site,
        Self::Tool,
    ];

    fn mark(self, entry: &str) -> String {
        let kind = match self {
            Self::Command => "command",
            Self::LockedCommand => "locked command",
            Self::OnlineCommand => "online command",
            Self::Site => "site",
            Self::Tool => "tool",
        };
        mark_of(&format!("{kind}: {entry}"))
    }
}

impl Allowed {
    pub fn load(data: Option<&Path>) -> Self {
        Self {
            approved: PerFolder::approved(data),
            older: OlderLists::load(data),
        }
    }

    pub fn of(&mut self, folder: &str) -> Lists {
        for (kind, entry) in self.older.take(folder) {
            self.add(folder, kind, &entry);
        }
        let approved = self.approved.of(folder);
        if approved.is_empty() {
            return Lists::default();
        }
        let mut lists = ProjectFile::of(folder).map(|file| file.read());
        let lists = lists.get_or_insert_default();
        for kind in Kind::ALL {
            let list = lists.of(kind);
            list.retain(|entry| approved.contains(&kind.mark(entry)));
        }
        std::mem::take(lists)
    }

    pub fn add(&mut self, folder: &str, kind: Kind, entry: &str) {
        if let Some(file) = ProjectFile::of(folder) {
            file.add(kind, entry);
            self.approved.add(folder, &kind.mark(entry));
        }
    }

    pub fn forget(&mut self, folder: &str) {
        self.approved.forget(folder);
        self.older.take(folder);
    }
}
