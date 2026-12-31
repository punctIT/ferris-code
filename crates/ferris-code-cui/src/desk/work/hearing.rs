use common::client::Update;
use common::client::store::{Applied, Link};
use common::{ClientRequest, ServerEvent, SessionId};

use crate::desk::marks::Touched;
use crate::desk::{Action, BlockKey, Desk, Dialog};

const NO_PANEL: &str = "This is the app for the terminal. It has no panel for web pages.";

impl Desk {
    pub fn hear(&mut self) -> bool {
        let mut heard = false;
        while let Some(update) = self.connection.try_recv() {
            heard = true;
            let now = self.now();
            match update {
                Update::Event(event) => self.hear_event(*event, now),
                Update::Lost => {
                    self.store.lose_service(now);
                    self.give_back_what_waits();
                    self.marks.something_changed();
                }
                Update::Incompatible => self.store.set_link(Link::Incompatible, now),
            }
        }
        heard
    }

    fn hear_event(&mut self, event: ServerEvent, now: f64) {
        let touched = Touched::by(&event);
        let applied = self.store.apply(event, now);
        self.mark(touched);
        if let Some(error) = self.store.error.take() {
            self.say(error);
        }
        match applied {
            Applied::Connected => self.connected(),
            Applied::FolderRead(info) => self.folder_read(info),
            Applied::SessionCreated(id) => self.session_created(id),
            Applied::SessionDeleted(id) => self.session_deleted(id),
            Applied::AsideStarted { session, aside } => {
                if self.shown == Some(session) {
                    self.look_into(aside);
                }
            }
            Applied::AnswerReady(_) | Applied::AnswerNeeded(_) => self.rings = true,
            Applied::PageWanted(session, _) => {
                let page = Err(NO_PANEL.into());
                self.connection
                    .send(ClientRequest::PageSeen { session, page });
            }
            Applied::PageShown { address, .. } => {
                self.wishes.push_back(Action::OpenLink(address));
            }
            Applied::SignInPage(page) => self.wishes.push_back(Action::OpenLink(page)),
            Applied::PlanProposed { session, plan } => {
                self.wishes
                    .push_back(Action::Ask(Dialog::Plan(session, plan)));
            }
            Applied::OwnProviderRefused(why) | Applied::McpServerRefused(why) => self.say(why),
            Applied::PlanEntered(name) => self.say(format!("{name} is ready to use.")),
            Applied::Refused => self.give_back_what_waits(),
            Applied::Nothing
            | Applied::FilesChanged(_)
            | Applied::FileChanged(_)
            | Applied::DesignsRead(_)
            | Applied::GitDone { .. }
            | Applied::OwnProviderSaved(_)
            | Applied::McpServerSaved(_) => {}
        }
    }

    fn mark(&mut self, touched: Touched) {
        match touched {
            Touched::Something => self.marks.something_changed(),
            Touched::Block(key) => self.marks.block_changed(key),
            Touched::Whole(session) => self.marks.whole_changed(session),
            Touched::LastBlock(session, message) => {
                let open = self.store.opened(session);
                let messages = open.map_or(&[][..], |open| &open.messages);
                let known = messages.iter().rev().find(|known| known.id == message);
                let block = known.map_or(0, |known| known.blocks.len().saturating_sub(1));
                self.marks.block_changed(BlockKey {
                    session,
                    message,
                    block,
                });
            }
        }
    }

    fn connected(&mut self) {
        self.read_again();
        if let Some(workspace) = self.opening.clone().or_else(|| self.workspace.clone()) {
            self.connection
                .send(ClientRequest::ReadFolder(workspace.folder));
        }
        let Some(id) = self.shown else {
            return;
        };
        if self.store.session(id).is_none() {
            self.say("This session is no longer available.");
            self.leave_session();
            return;
        }
        self.connection.send(ClientRequest::OpenSession(id));
        if let Some(side) = self.side {
            self.connection.send(ClientRequest::OpenSession(side));
        }
    }

    fn session_created(&mut self, id: SessionId) {
        let Some(text) = self.waits_for_session.take() else {
            return;
        };
        self.show_session(id);
        self.send_prompt(id, text);
    }

    fn session_deleted(&mut self, id: SessionId) {
        if self.side == Some(id) {
            self.side = None;
        }
        if self.shown == Some(id) {
            self.leave_session();
        }
    }

    fn give_back_what_waits(&mut self) {
        if let Some(text) = self.waits_for_session.take() {
            self.draft = Some(text);
        }
    }
}
