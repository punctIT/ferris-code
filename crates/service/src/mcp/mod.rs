mod choices;
mod draft;
mod own_servers;
mod shown_servers;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use agent::mcp::{Logins, Servers, State, in_project, mark_of};
use agent::project::workspace::Boundary;
use agent::provider::Provider;
use common::{McpDraft, McpServer, Origin};
use tokio::runtime::Handle;

use crate::consent::real_name;
use crate::mcp::choices::Choices;
use crate::storage::{Keys, SafePasses};

const REST_AFTER: Duration = Duration::from_secs(30 * 60);
const LENGTH_OF_A_MARK: usize = 16;

#[derive(Clone)]
pub struct Pool {
    pub folder: Option<PathBuf>,
    choices: Arc<Mutex<Choices>>,
    pub servers: Arc<Servers>,
}

struct Opened {
    key: Option<String>,
    asked_as: BTreeSet<Option<String>>,
    used: Instant,
    pool: Pool,
}

pub struct McpServers {
    choices: Arc<Mutex<Choices>>,
    logins: Logins,
    opened: Vec<Opened>,
}

fn place_of_a_pass(server: &str) -> String {
    let host = server.split('/').nth(2).unwrap_or_default();
    let mark = &mark_of(server)[..LENGTH_OF_A_MARK];
    format!("mcp-sign-in/{host}/{mark}")
}

fn lock(choices: &Mutex<Choices>) -> MutexGuard<'_, Choices> {
    choices.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Pool {
    pub fn refresh(&self, may_read_the_project: bool) {
        let folder = self.folder.as_deref().filter(|_| may_read_the_project);
        let boundary = folder.and_then(|folder| Boundary::new(folder).ok());
        let project = boundary.map(|boundary| in_project(&boundary));
        let choices = lock(&self.choices);
        let folder = self
            .folder
            .as_ref()
            .map(|folder| folder.display().to_string());
        self.servers
            .update(choices.wanted(folder.as_deref(), project.unwrap_or_default()));
    }

    pub fn start(&self, name: &str) {
        if let Some(server) = self.servers.named(name) {
            server.start();
        }
    }

    fn is_busy(&self) -> bool {
        let mut servers = self.servers.all().into_iter();
        servers.any(|server| matches!(server.state(), State::Starting | State::Ready(_)))
    }
}

impl McpServers {
    pub fn load(data: Option<&Path>, keys: Arc<dyn Keys>) -> Self {
        Self {
            logins: Logins::new(Arc::new(SafePasses::new(keys.clone(), place_of_a_pass))),
            choices: Arc::new(Mutex::new(Choices::load(data, keys))),
            opened: Vec::new(),
        }
    }

    pub fn open(
        &mut self,
        folder: Option<&str>,
        client: &Provider,
        runtime: &Handle,
        tell: impl Fn(Option<String>) + Send + Sync + 'static,
    ) -> Pool {
        let key = folder.and_then(real_name);
        let known = self.opened.iter_mut().find(|opened| opened.key == key);
        let asked_as = folder.map(str::to_owned);
        if let Some(opened) = known {
            opened.asked_as.insert(asked_as);
            opened.used = Instant::now();
            return opened.pool.clone();
        }
        let folder = key.as_ref().map(PathBuf::from);
        let whose = key.clone();
        let tell = move || tell(whose.clone());
        let logins = self.logins.clone();
        let servers = Servers::new(folder.clone(), client, logins, runtime.clone(), tell);
        let pool = Pool {
            folder,
            choices: self.choices.clone(),
            servers: Arc::new(servers),
        };
        self.opened.push(Opened {
            key,
            asked_as: [asked_as].into(),
            used: Instant::now(),
            pool: pool.clone(),
        });
        pool
    }

    pub fn pools(&self) -> Vec<Pool> {
        self.opened
            .iter()
            .map(|opened| opened.pool.clone())
            .collect()
    }

    pub fn shown(&self, key: &Option<String>) -> Vec<(Option<String>, Vec<McpServer>)> {
        let Some(opened) = self.opened.iter().find(|opened| opened.key == *key) else {
            return Vec::new();
        };
        let servers = opened.pool.servers.all();
        let servers: Vec<McpServer> = servers
            .iter()
            .map(|server| shown_servers::shown(server))
            .collect();
        let folders = opened.asked_as.iter().cloned();
        folders.map(|folder| (folder, servers.clone())).collect()
    }

    pub fn save(&self, draft: McpDraft) -> Result<Vec<String>, String> {
        lock(&self.choices).own.save(draft)
    }

    pub fn remove(&self, name: &str) -> Result<(), String> {
        let mut choices = lock(&self.choices);
        let link = choices.own.link_of(name);
        choices.own.remove(name)?;
        if let Some(link) = link.filter(|link| !choices.own.uses(link)) {
            self.logins.forget(&link);
        }
        Ok(())
    }

    pub fn switch(&self, folder: Option<&str>, name: &str, on: bool) {
        let key = folder.and_then(real_name);
        let opened = self.opened.iter().find(|opened| opened.key == key);
        let Some(server) = opened.and_then(|opened| opened.pool.servers.named(name)) else {
            return;
        };
        let mut choices = lock(&self.choices);
        match (server.definition.origin, folder) {
            (Origin::Personal, _) => choices.own.switch(name, on),
            (_, Some(folder)) if on => choices.allow(folder, &server.definition),
            (_, Some(folder)) => choices.turn_off(folder, name),
            (_, None) => {}
        }
    }

    pub fn forget(&self, folder: &str) {
        lock(&self.choices).forget(folder);
    }

    pub fn always_allow(&self, folder: &str, whole: &str) {
        lock(&self.choices).always_allow(folder, whole);
    }

    pub fn used(&mut self, folder: Option<&str>) {
        let key = folder.and_then(real_name);
        for opened in &mut self.opened {
            if opened.key == key {
                opened.used = Instant::now();
            }
        }
    }

    pub fn next_rest(&self) -> Option<Instant> {
        let busy = self.opened.iter().filter(|opened| opened.pool.is_busy());
        busy.map(|opened| opened.used + REST_AFTER).min()
    }

    pub fn rest(&mut self, now: Instant, working: &BTreeSet<Option<String>>) {
        for opened in &mut self.opened {
            if working.contains(&opened.key) {
                opened.used = now;
            } else if opened.used + REST_AFTER <= now {
                opened.pool.servers.stop_all();
            }
        }
    }

    pub fn stop_all(&self) {
        for opened in &self.opened {
            opened.pool.servers.stop_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_server_has_a_place_for_its_pass() {
        let place = place_of_a_pass("https://mcp.example.com/a");
        assert!(place.starts_with("mcp-sign-in/mcp.example.com/"));
        assert_ne!(place, place_of_a_pass("https://mcp.example.com/b"));
    }
}
