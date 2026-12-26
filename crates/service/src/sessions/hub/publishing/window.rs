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
        if in_the_panel {
            self.panel = Some(session);
        } else if self.page != Some(session) {
            (self.page, self.panel) = (Some(session), None);
        }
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

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    #[test]
    fn what_was_open_next_to_a_conversation_closes_with_it() {
        let mut window = Window::new(1, channel().0);
        let [first, helper, second] = [1, 2, 3].map(SessionId);
        window.opened(first, false);
        window.opened(helper, true);
        window.opened(first, false);
        assert!(window.shows(first) && window.shows(helper));
        window.opened(second, false);
        assert!(window.shows(second));
        assert!(!window.shows(first) && !window.shows(helper));
    }
}
