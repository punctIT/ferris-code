use std::collections::BTreeSet;
use std::path::Path;
use std::thread;
use std::time::Instant;

use common::{FolderAccess, McpDraft, McpSignIn, ServerEvent, SessionId};

use crate::consent::real_name;
use crate::mcp::Pool;
use crate::server::ClientId;
use crate::sessions::hub::publishing::To;
use crate::sessions::hub::{Hub, News};

impl Hub {
    pub(super) fn servers_in(&mut self, folder: Option<&str>) -> Pool {
        let tell = self.tell.clone();
        self.mcp
            .open(folder, &self.client, self.runtime.handle(), move |folder| {
                let _ = tell.send(News::ServersChanged(folder));
            })
    }

    fn trusts(&self, folder: Option<&Path>) -> bool {
        folder.is_some_and(|folder| self.trust.trusted.access(folder) == FolderAccess::Trusted)
    }

    pub(super) fn read_servers(&mut self, folder: Option<&str>) {
        let pool = self.servers_in(folder);
        let trusted = self.trusts(folder.map(Path::new));
        thread::spawn(move || pool.refresh(trusted));
    }

    pub(super) fn servers_changed(&self, then_start: Option<(Pool, Vec<String>)>) {
        let pools: Vec<(Pool, bool)> = self
            .mcp
            .pools()
            .into_iter()
            .map(|pool| {
                let trusted = self.trusts(pool.folder.as_deref());
                (pool, trusted)
            })
            .collect();
        thread::spawn(move || {
            for (pool, trusted) in pools {
                pool.refresh(trusted);
            }
            if let Some((here, names)) = then_start {
                for name in names {
                    here.start(&name);
                }
            }
        });
    }

    pub(super) fn save_server(&mut self, app: ClientId, folder: Option<&str>, draft: McpDraft) {
        match self.mcp.save(draft) {
            Ok(names) => {
                if let Some(name) = names.first() {
                    let saved = ServerEvent::McpServerSaved(name.clone());
                    self.emit(To::Only(app), &saved);
                }
                let here = self.servers_in(folder);
                self.servers_changed(Some((here, names)));
            }
            Err(problem) => {
                self.emit(To::Only(app), &ServerEvent::McpServerRefused(problem));
            }
        }
    }

    pub(super) fn remove_server(&mut self, app: ClientId, name: &str) {
        if let Err(problem) = self.mcp.remove(name) {
            self.complain(To::Only(app), None, problem);
        }
        self.servers_changed(None);
    }

    pub(super) fn switch_server(&mut self, folder: Option<&str>, name: String, on: bool) {
        self.mcp.switch(folder, &name, on);
        let started = on.then(|| (self.servers_in(folder), vec![name]));
        self.servers_changed(started);
    }

    pub(super) fn start_server(&mut self, folder: Option<&str>, name: &str) {
        self.servers_in(folder).start(name);
    }

    pub(super) fn sign_in_server(
        &mut self,
        app: ClientId,
        folder: Option<&str>,
        name: &str,
        step: McpSignIn,
    ) {
        let Some(server) = self.servers_in(folder).servers.named(name) else {
            return;
        };
        match step {
            McpSignIn::Start => {
                let tell = self.tell.clone();
                server.sign_in(move |page| {
                    let _ = tell.send(News::SignInPage(app, page));
                });
            }
            McpSignIn::GiveUp => server.give_up_signing_in(),
            McpSignIn::Leave => server.sign_out(),
        }
    }

    pub(super) fn publish_servers(&self, key: &Option<String>) {
        for (folder, servers) in self.mcp.shown(key) {
            self.emit(To::Everyone, &ServerEvent::McpServers { folder, servers });
        }
    }

    pub(super) fn folder_of(&self, id: SessionId) -> Option<String> {
        let workspace = self.session(id)?.summary.workspace.as_ref();
        workspace.map(|workspace| workspace.folder.clone())
    }

    pub(super) fn rest_servers(&mut self, now: Instant) {
        let running = self.sessions.iter().filter(|s| s.run.is_some());
        let folders = running.filter_map(|s| s.summary.workspace.as_ref());
        let working: BTreeSet<Option<String>> = folders.map(|w| real_name(&w.folder)).collect();
        self.mcp.rest(now, &working);
    }
}
