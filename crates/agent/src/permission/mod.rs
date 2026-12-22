mod grants;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use common::{Concern, PermissionMode};

use crate::mcp::ServedTool;
use crate::web::Address;
use crate::workspace::Place;
pub use grants::{Grants, Reach};

const ONLY_PLANS: &str = "The user has chosen plan mode: nothing can be changed and no command can run. Show your plan with propose_plan instead.";
const KEPT_BY_GIT: &str = "What git keeps in .git can't be changed with this tool.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Ask(Concern),
    Never(&'static str),
}

#[derive(Debug, Default)]
pub struct Permissions {
    pub grants: Grants,
    mode: Mutex<PermissionMode>,
    commands: Mutex<BTreeSet<String>>,
    served: Mutex<BTreeSet<String>>,
    sites: Mutex<BTreeSet<String>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Permissions {
    pub fn mode(&self) -> PermissionMode {
        *lock(&self.mode)
    }

    pub fn set_mode(&self, mode: PermissionMode) {
        *lock(&self.mode) = mode;
    }

    pub fn only_plans(&self) -> bool {
        self.mode().only_plans()
    }

    pub fn set_commands(&self, always_allowed: BTreeSet<String>) {
        *lock(&self.commands) = always_allowed;
    }

    pub fn always_allow(&self, command: &str) {
        lock(&self.commands).insert(command.to_owned());
    }

    pub fn set_served(&self, always_allowed: BTreeSet<String>) {
        *lock(&self.served) = always_allowed;
    }

    pub fn always_allow_served(&self, tool: &ServedTool) {
        lock(&self.served).insert(tool.title());
    }

    pub fn serve(&self, tool: &ServedTool) -> Verdict {
        if self.only_plans() && !tool.only_reads {
            Verdict::Never(ONLY_PLANS)
        } else if lock(&self.served).contains(&tool.title()) {
            Verdict::Fine
        } else {
            Verdict::Ask(Concern::UsesServer)
        }
    }

    pub fn allow_sites(&self, always_allowed: BTreeSet<String>) {
        lock(&self.sites).extend(always_allowed);
    }

    pub fn always_allow_site(&self, address: &Address) {
        lock(&self.sites).insert(address.site());
    }

    pub fn visit(&self, address: &Address) -> Verdict {
        if lock(&self.sites).contains(&address.site()) {
            Verdict::Fine
        } else if address.is_nearby() {
            Verdict::Ask(Concern::OpensNearby)
        } else {
            Verdict::Ask(Concern::OpensSite)
        }
    }

    pub fn read(&self, place: &Place) -> Verdict {
        let concern = self.grants.concern(place, Reach::Read);
        concern.map_or(Verdict::Fine, Verdict::Ask)
    }

    pub fn change(&self, place: &Place) -> Verdict {
        if kept_by_git(&place.path) {
            return Verdict::Never(KEPT_BY_GIT);
        }
        if self.only_plans() {
            return Verdict::Never(ONLY_PLANS);
        }
        if let Some(concern) = self.grants.concern(place, Reach::Change) {
            return Verdict::Ask(concern);
        }
        match self.mode() {
            PermissionMode::AutoAcceptEdits => Verdict::Fine,
            PermissionMode::AskBeforeEdits | PermissionMode::Plan => {
                Verdict::Ask(Concern::ChangesFiles)
            }
        }
    }

    pub fn run(&self, command: &str) -> Verdict {
        if self.only_plans() {
            Verdict::Never(ONLY_PLANS)
        } else if lock(&self.commands).contains(command) {
            Verdict::Fine
        } else {
            Verdict::Ask(Concern::RunsCommand)
        }
    }
}

fn kept_by_git(path: &Path) -> bool {
    path.components().any(|part| {
        let name = part.as_os_str().to_string_lossy();
        name.trim_end_matches(['.', ' '])
            .eq_ignore_ascii_case(".git")
    })
}
