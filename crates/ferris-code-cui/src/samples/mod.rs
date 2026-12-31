mod chat;
mod conversation;
mod extras;
mod strokes;
mod world;

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Mutex, PoisonError};

use appcui::system::{App, Theme};
use common::client::{Connection, Update};
use common::fake::TestFolder;
use common::{ClientRequest, ServerEvent, SessionId};

use crate::desk::{Action, Desk, Shared};

pub use chat::{A_CHAT, a_chat};
pub use conversation::{MAIN, conversation, opened, permission, with};
pub use strokes::{letters, press, with_ctrl, with_shift};
pub use world::{A_FOLDER, summary, welcome};

const A_WHILE: &str = "Screen.Paint('after')\nScreen.Paint('at the end')";

static ONE_SCREEN: Mutex<()> = Mutex::new(());

pub struct Trial {
    pub desk: Shared,
    tell: Sender<Update>,
    requests: Receiver<ClientRequest>,
    data: TestFolder,
}

impl Trial {
    pub fn new(name: &str) -> Self {
        let (connection, tell, requests) = Connection::fake();
        let data = TestFolder::new(&format!("terminal-{name}"));
        let desk = Desk::new(connection, Some(data.path().to_owned()), None);
        let desk = Shared::new(desk);
        desk.write().saved.is_still = true;
        Self {
            desk,
            tell,
            requests,
            data,
        }
    }

    pub fn connected(name: &str) -> Self {
        let trial = Self::new(name);
        trial.hears(ServerEvent::Welcome(welcome()));
        trial
    }

    pub fn in_session(name: &str) -> Self {
        let trial = Self::connected(name);
        trial.desk.write().act(Action::Open(SessionId(MAIN)));
        trial.hears(opened(conversation()));
        trial
    }

    pub fn has_everything(&self) {
        for event in extras::extras() {
            self.hears(event);
        }
    }

    pub fn hears(&self, event: ServerEvent) {
        self.tells(Update::Event(Box::new(event)));
    }

    pub fn loses_the_service(&self) {
        self.tells(Update::Lost);
    }

    pub fn tells(&self, update: Update) {
        self.tell.send(update).unwrap();
        self.desk.write().hear();
    }

    pub fn asked(&self) -> Vec<ClientRequest> {
        self.requests.try_iter().collect()
    }

    pub fn data(&self) -> &TestFolder {
        &self.data
    }

    pub fn runs(&self, width: u16, height: u16, script: &str) {
        let _alone = ONE_SCREEN.lock().unwrap_or_else(PoisonError::into_inner);
        let desk = self.desk.clone();
        (desk.write().wide, desk.write().room) = (width.into(), height.into());
        App::main_window(move || crate::app::window(desk))
            .size(appcui::graphics::Size::new(width.into(), height.into()))
            .theme(theme())
            .app_bar()
            .command_bar()
            .debug_script(&format!("{script}\n{A_WHILE}"))
            .run()
            .expect("a screen for the test");
    }
}

fn theme() -> Theme {
    crate::look::theme(crate::look::colors())
}
