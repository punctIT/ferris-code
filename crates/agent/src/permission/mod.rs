mod grants;
mod project_lock;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use common::{Concern, PermissionMode};

use crate::mcp::ServedTool;
use crate::project::workspace::Place;
use crate::web::Address;
pub use grants::{Grants, Reach};
use project_lock::ProjectLock;

pub const FERRIS_FOLDER: &str = ".ferris";
pub const ALLOWED_FILE: &str = "allowed.toml";

const ONLY_PLANS: &str = "The user has chosen plan mode: nothing can be changed and no command can run. Show your plan with propose_plan instead.";
const KEPT_BY_GIT: &str = "What git keeps in .git can't be changed with this tool.";
const ONLY_THE_USER: &str = "Only the user says what is always allowed in this project.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Ask(Concern),
    Never(&'static str),
}

#[derive(Debug, Default)]
pub struct Permissions {
    pub grants: Grants,
    pub project_lock: ProjectLock,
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

    pub fn never_asks(&self) -> bool {
        self.mode().never_asks()
    }

    fn ask(&self, concern: Concern) -> Verdict {
        if self.mode().allows(concern) {
            Verdict::Fine
        } else {
            Verdict::Ask(concern)
        }
    }

    pub fn start_server(&self) -> Verdict {
        self.ask(Concern::StartsServer)
    }

    pub fn set_commands(&self, anywhere: BTreeSet<String>, locked: BTreeSet<String>) {
        let locked = locked.iter().map(|command| when_locked(command));
        *lock(&self.commands) = locked.chain(anywhere).collect();
    }

    pub fn keeps_in_the_project(&self, command: &str) -> bool {
        self.project_lock.holds(command) && !lock(&self.commands).contains(command)
    }

    pub fn always_allow(&self, command: &str, locked: bool) {
        let command = if locked {
            when_locked(command)
        } else {
            command.to_owned()
        };
        lock(&self.commands).insert(command);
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
            self.ask(Concern::UsesServer)
        }
    }

    pub fn allow_sites(&self, always_allowed: BTreeSet<String>) {
        lock(&self.sites).extend(always_allowed);
    }

    pub fn always_allow_site(&self, address: &Address) {
        lock(&self.sites).insert(address.site());
    }

    pub fn always_allow_search(&self, engine: &str) {
        lock(&self.sites).insert(search_with(engine));
    }

    pub fn search_web(&self, engine: &str) -> Verdict {
        if lock(&self.sites).contains(&search_with(engine)) {
            Verdict::Fine
        } else {
            self.ask(Concern::SearchesWeb)
        }
    }

    pub fn allow_seeing(&self, address: &Address) {
        lock(&self.sites).insert(seeing(address));
    }

    pub fn see(&self, address: &Address) -> Verdict {
        if lock(&self.sites).contains(&seeing(address)) {
            Verdict::Fine
        } else {
            self.ask(Concern::SeesPage)
        }
    }

    pub fn allow_using(&self, address: &Address) {
        lock(&self.sites).insert(using(address));
    }

    pub fn use_page(&self, address: &Address) -> Verdict {
        if self.only_plans() {
            Verdict::Never(ONLY_PLANS)
        } else if lock(&self.sites).contains(&using(address)) {
            Verdict::Fine
        } else {
            self.ask(Concern::UsesPage)
        }
    }

    pub fn visit(&self, address: &Address) -> Verdict {
        if lock(&self.sites).contains(&address.site()) {
            Verdict::Fine
        } else if address.is_nearby() {
            self.ask(Concern::OpensNearby)
        } else {
            self.ask(Concern::OpensSite)
        }
    }

    pub fn read(&self, place: &Place) -> Verdict {
        let concern = self.grants.concern(place, Reach::Read);
        concern.map_or(Verdict::Fine, |concern| self.ask(concern))
    }

    pub fn change(&self, place: &Place) -> Verdict {
        if kept_by_git(&place.path) {
            return Verdict::Never(KEPT_BY_GIT);
        }
        if says_what_is_allowed(&place.path) {
            return Verdict::Never(ONLY_THE_USER);
        }
        if self.only_plans() {
            return Verdict::Never(ONLY_PLANS);
        }
        let concern = self.grants.concern(place, Reach::Change);
        self.ask(concern.unwrap_or(Concern::ChangesFiles))
    }

    pub fn leave_the_lock(&self, command: &str) -> Verdict {
        if self.only_plans() {
            Verdict::Never(ONLY_PLANS)
        } else if lock(&self.commands).contains(command) {
            Verdict::Fine
        } else {
            Verdict::Ask(Concern::LockStoppedIt)
        }
    }

    pub fn run(&self, command: &str, locked: bool) -> Verdict {
        let allowed = lock(&self.commands);
        if self.only_plans() {
            Verdict::Never(ONLY_PLANS)
        } else if allowed.contains(command) || (locked && allowed.contains(&when_locked(command))) {
            Verdict::Fine
        } else if locked {
            self.ask(Concern::RunsLocked)
        } else {
            self.ask(Concern::RunsCommand)
        }
    }
}

fn when_locked(command: &str) -> String {
    format!(" in the project: {command}")
}

pub fn search_with(engine: &str) -> String {
    format!("search with {engine}")
}

fn seeing(address: &Address) -> String {
    format!("see {}", address.site())
}

fn using(address: &Address) -> String {
    format!("use {}", address.site())
}

fn kept_by_git(path: &Path) -> bool {
    path.iter().any(|part| is_named(part, ".git"))
}

fn says_what_is_allowed(path: &Path) -> bool {
    let folder = path.parent().and_then(Path::file_name);
    folder.is_some_and(|folder| is_named(folder, FERRIS_FOLDER))
        && path
            .file_name()
            .is_some_and(|name| is_named(name, ALLOWED_FILE))
}

fn is_named(part: &OsStr, name: &str) -> bool {
    let part = part.to_string_lossy();
    part.trim_end_matches(['.', ' ']).eq_ignore_ascii_case(name)
}
