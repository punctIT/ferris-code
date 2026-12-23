mod spending;

use std::sync::mpsc::Sender;

use common::{ServerEvent, SessionId, SessionSummary, Welcome};

use crate::server::ClientId;
use crate::sessions::hub::Hub;

#[derive(Clone, Copy)]
pub enum To {
    Everyone,
    Only(ClientId),
    Others(ClientId),
}

impl Hub {
    pub(super) fn emit(&self, to: To, event: &ServerEvent) {
        for (app, events) in &self.apps {
            let wanted = match to {
                To::Everyone => true,
                To::Only(id) => id == *app,
                To::Others(id) => id != *app,
            };
            if wanted {
                let _ = events.send(event.clone());
            }
        }
    }

    pub(super) fn events_of(&self, app: ClientId) -> Option<Sender<ServerEvent>> {
        let known = self.apps.iter().find(|(id, _)| *id == app);
        known.map(|(_, events)| events.clone())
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
        }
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
        if let Some(session) = self.session(id) {
            let details = session.details(self.providers.connected());
            let changed = ServerEvent::DetailsChanged {
                session: id,
                details,
            };
            self.emit(To::Everyone, &changed);
        }
    }
}
