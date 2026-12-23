mod server;

use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use reqwest::Client;
use tokio::runtime::Handle;

use crate::mcp::definition::Definition;
use crate::mcp::login::Logins;
use crate::mcp::tool::ServedTool;
use crate::provider::Provider;
pub use server::{Server, State};

type Tell = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allowance {
    Given,
    Wanted,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub definition: Definition,
    pub allowance: Allowance,
}

#[derive(Clone)]
struct Around {
    folder: Option<PathBuf>,
    http: Client,
    logins: Logins,
    runtime: Handle,
    tell: Tell,
}

#[derive(Default)]
pub struct Servers {
    around: Option<Around>,
    list: Mutex<Vec<Arc<Server>>>,
}

impl Servers {
    pub fn new(
        folder: Option<PathBuf>,
        provider: &Provider,
        logins: Logins,
        runtime: Handle,
        tell: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let around = Around {
            folder,
            http: provider.http().clone(),
            logins,
            runtime,
            tell: Arc::new(tell),
        };
        Self {
            around: Some(around),
            list: Mutex::default(),
        }
    }

    fn list(&self) -> MutexGuard<'_, Vec<Arc<Server>>> {
        self.list.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn update(&self, wanted: Vec<Wanted>) {
        let Some(around) = &self.around else {
            return;
        };
        let mut list = self.list();
        let mut old = std::mem::take(&mut *list);
        for wanted in wanted {
            let known = old.iter().position(|s| s.definition == wanted.definition);
            let server = match known {
                Some(place) => old.swap_remove(place),
                None => Arc::new(Server::new(wanted.definition, around.clone())),
            };
            server.set_allowance(wanted.allowance);
            list.push(server);
        }
        drop(list);
        for server in old {
            server.stop();
        }
        (around.tell)();
    }

    pub fn all(&self) -> Vec<Arc<Server>> {
        self.list().clone()
    }

    pub fn named(&self, name: &str) -> Option<Arc<Server>> {
        self.list()
            .iter()
            .find(|server| server.definition.name == name)
            .cloned()
    }

    pub fn tools(&self) -> Vec<Arc<ServedTool>> {
        let mut tools: Vec<Arc<ServedTool>> = Vec::new();
        for tool in self.list().iter().flat_map(|server| server.tools()) {
            if !tools.iter().any(|known| known.full_name == tool.full_name) {
                tools.push(tool);
            }
        }
        tools
    }

    pub fn about(&self) -> Option<String> {
        let mut text = String::new();
        for server in self.list().iter() {
            if let Some(about) = server.about() {
                let name = &server.definition.name;
                text += &format!("\n\nThe MCP server {name} says about its tools:\n{about}");
            }
        }
        (!text.is_empty()).then(|| text.trim_start().to_owned())
    }

    pub fn stop_all(&self) {
        for server in self.all() {
            server.stop();
        }
    }
}

impl Drop for Servers {
    fn drop(&mut self) {
        self.stop_all();
    }
}

impl fmt::Debug for Servers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Servers").finish_non_exhaustive()
    }
}
