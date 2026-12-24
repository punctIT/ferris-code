use std::sync::mpsc::Sender;

use common::{ServerEvent, SessionId};

use crate::server::ClientId;

pub struct Window {
    pub app: ClientId,
    events: Sender<ServerEvent>,
    page: Option<SessionId>,
    panel: Option<SessionId>,
}

impl Window {
    pub fn new(app: ClientId, events: Sender<ServerEvent>) -> Self {
        Self {
            app,
            events,
            page: None,
            panel: None,
        }
    }

    pub fn opened(&mut self, session: SessionId, in_the_panel: bool) {
        let place = if in_the_panel {
            &mut self.panel
        } else {
            &mut self.page
        };
        *place = Some(session);
    }

    pub fn shows(&self, session: SessionId) -> bool {
        [self.page, self.panel].contains(&Some(session))
    }

    pub fn tell(&self, event: &ServerEvent) {
        if event.only_where_open().is_none_or(|open| self.shows(open)) {
            let _ = self.events.send(event.clone());
        }
    }

    pub fn wire(&self) -> Sender<ServerEvent> {
        self.events.clone()
    }
}
