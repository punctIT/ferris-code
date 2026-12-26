pub(super) mod saving;
mod spending;
pub(super) mod window;

use std::sync::mpsc::Sender;

use common::{ServerEvent, SessionId, SessionSummary, Welcome};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::window::Window;

#[derive(Clone, Copy)]
pub enum To {
    Everyone,
    Only(ClientId),
    Others(ClientId),
}

impl Hub {
    pub(super) fn emit(&self, to: To, event: &ServerEvent) {
        for window in &self.windows {
            let wanted = match to {
                To::Everyone => true,
                To::Only(app) => app == window.app,
                To::Others(app) => app != window.app,
            };
            if wanted {
                window.tell(event);
            }
        }
    }

    pub(super) fn events_of(&self, app: ClientId) -> Option<Sender<ServerEvent>> {
        let known = self.windows.iter().find(|window| window.app == app);
        known.map(Window::wire)
    }

    pub(super) fn complain(&self, to: To, session: Option<SessionId>, message: String) {
        self.emit(to, &ServerEvent::Error { session, message });
    }

    pub(super) fn summaries(&self) -> Vec<SessionSummary> {
        self.sessions.iter().map(|s| s.summary.clone()).collect()
    }

    pub(super) fn welcome(&self) -> Welcome {
        Welcome {
            version: env!("CARGO_PKG_VERSION").into(),
            about: "on this computer".into(),
            sessions: self.summaries(),
            models: self.providers.models(),
            default_model: self.providers.default_model(),
            providers: self.providers.infos(),
            search: self.search.info(),
            lock: self.lock.info(),
            agent_models: self.agent_models.allowed(),
            releases: self.releases.info(),
        }
    }

    pub(super) fn publish_releases(&self) {
        self.emit(To::Everyone, &ServerEvent::Releases(self.releases.info()));
    }

    pub(super) fn publish_providers(&self) {
        let providers = ServerEvent::Providers(self.providers.infos());
        self.emit(To::Everyone, &providers);
        self.emit(
            To::Everyone,
            &ServerEvent::Models {
                models: self.providers.models(),
                default_model: self.providers.default_model(),
            },
        );
        for session in self.sessions.iter().filter(|s| s.talk.is_some()) {
            self.publish_details(session.summary.id);
        }
    }

    pub(super) fn publish_details(&self, id: SessionId) {
        let is_open = self.windows.iter().any(|window| window.shows(id));
        if let Some(session) = self.session(id).filter(|_| is_open) {
            let details = session.details(self.providers.connected());
            let changed = ServerEvent::DetailsChanged {
                session: id,
                details,
            };
            self.emit(To::Everyone, &changed);
        }
    }
}
