mod action;
mod command;
mod marks;
mod saved;
#[cfg(test)]
mod tests;
mod work;

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use common::client::Connection;
use common::client::store::{OpenSession, Store};
use common::client::words::Greeting;
use common::{Choice, ClientRequest, Prompts, SessionId, SessionKind, SessionSummary, Workspace};

use crate::desk::marks::Marks;
use crate::ferris::Feelings;

pub use action::{Action, BlockKey, Dialog};
pub use command::{Command, Scope};
pub use saved::Saved;
pub use work::Panel;

const A_NOTE: f64 = 7.0;

#[derive(Clone)]
pub struct Shared(Rc<RefCell<Desk>>);

pub struct Desk {
    pub store: Store,
    pub saved: Saved,
    pub kind: SessionKind,
    pub shown: Option<SessionId>,
    pub side: Option<SessionId>,
    pub workspace: Option<Workspace>,
    pub opening: Option<Workspace>,
    pub greeting: Greeting,
    pub marks: Marks,
    pub turned: HashSet<BlockKey>,
    pub shows_thinking: HashSet<SessionId>,
    pub note: Option<(String, f64)>,
    pub draft: Option<String>,
    pub leaves: bool,
    pub shows_sessions: bool,
    pub shows_details: bool,
    pub shows_ferris: bool,
    pub asked: Option<Panel>,
    pub unrolled: HashSet<String>,
    pub dialogs: usize,
    pub room: u32,
    pub wide: u32,
    pub touched: Cell<f64>,
    pub sleeps: Cell<bool>,
    pub ferris: Feelings,
    pub rings: bool,
    elsewhere: Option<SessionId>,
    knows_full_auto: bool,
    waits_for_session: Option<String>,
    wishes: VecDeque<Action>,
    connection: Connection,
    data: Option<PathBuf>,
    started: Instant,
    since: f64,
}

impl Shared {
    pub fn new(desk: Desk) -> Self {
        Self(Rc::new(RefCell::new(desk)))
    }

    pub fn read(&self) -> Ref<'_, Desk> {
        self.0.borrow()
    }

    pub fn write(&self) -> RefMut<'_, Desk> {
        self.0.borrow_mut()
    }

    pub fn wish(&self, action: Action) {
        self.write().wishes.push_back(action);
    }

    pub fn next_wish(&self) -> Option<Action> {
        self.write().wishes.pop_front()
    }

    pub fn next_quiet_wish(&self) -> Option<Action> {
        let mut desk = self.write();
        let is_quiet = |wish: &Action| !matches!(wish, Action::Ask(_));
        let place = desk.wishes.iter().position(is_quiet)?;
        desk.wishes.remove(place)
    }
}

impl Desk {
    pub fn new(connection: Connection, data: Option<PathBuf>, folder: Option<String>) -> Self {
        let saved = data.as_deref().map(Saved::read).unwrap_or_default();
        Self {
            store: Store::default(),
            saved,
            kind: SessionKind::Code,
            shown: None,
            side: None,
            workspace: None,
            opening: folder.map(|folder| Workspace {
                folder,
                branch: None,
            }),
            greeting: Greeting::default(),
            marks: Marks::default(),
            turned: HashSet::new(),
            shows_thinking: HashSet::new(),
            note: None,
            draft: None,
            leaves: false,
            shows_sessions: false,
            shows_details: false,
            shows_ferris: false,
            asked: None,
            unrolled: HashSet::new(),
            dialogs: 0,
            room: 0,
            wide: 0,
            touched: Cell::new(0.0),
            sleeps: Cell::new(false),
            ferris: Feelings::default(),
            rings: false,
            elsewhere: None,
            knows_full_auto: false,
            waits_for_session: None,
            wishes: VecDeque::new(),
            connection,
            data,
            started: Instant::now(),
            since: 0.0,
        }
    }

    pub fn now(&self) -> f64 {
        self.since + self.started.elapsed().as_secs_f64()
    }

    #[cfg(test)]
    pub fn skips(&mut self, seconds: f64) {
        self.since += seconds;
    }

    pub fn session(&self) -> Option<&SessionSummary> {
        self.store.session(self.shown?)
    }

    pub fn open(&self) -> Option<&OpenSession> {
        let open = self.store.open.as_ref();
        open.filter(|open| Some(open.summary.id) == self.shown)
    }

    pub fn talk(&self) -> Option<&OpenSession> {
        match self.side {
            Some(side) => self.store.opened(side),
            None => self.open(),
        }
    }

    pub fn is_chat(&self) -> bool {
        self.kind == SessionKind::Chat
    }

    pub fn other_kind(&self) -> SessionKind {
        match self.kind {
            SessionKind::Code => SessionKind::Chat,
            SessionKind::Chat => SessionKind::Code,
        }
    }

    pub fn place(&self) -> Option<&Workspace> {
        match self.shown {
            Some(_) => self.session()?.workspace.as_ref(),
            None => self.workspace.as_ref().filter(|_| !self.is_chat()),
        }
    }

    pub fn folder(&self) -> Option<&str> {
        self.place().map(|workspace| workspace.folder.as_str())
    }

    pub fn prompts(&self) -> &Prompts {
        self.store.prompts(self.folder())
    }

    pub fn choice(&self) -> Choice {
        let own = self.session().and_then(|session| session.choice.as_ref());
        let is_known = own.is_some_and(|own| self.store.model(&own.model).is_some());
        let mut choice = own.cloned().unwrap_or_else(|| self.saved.choice());
        if !is_known {
            let usual = self.store.model(&self.saved.model);
            let usual = usual.filter(|model| model.available);
            choice.model = usual.map_or(&self.store.default_model, |m| &m.id).clone();
        }
        choice
    }

    pub fn scope(&self) -> Scope {
        Scope {
            kind: self.kind,
            in_session: self.shown.is_some(),
            in_folder: self.folder().is_some(),
            mode: self.choice().mode,
        }
    }

    pub fn is_open(&self, key: BlockKey, usually: bool) -> bool {
        usually != self.turned.contains(&key)
    }

    pub fn is_folded(&self, name: &str) -> bool {
        self.saved.folded.iter().any(|known| known == name)
    }

    pub fn has_fresh_note(&self) -> bool {
        let note = self.note.as_ref();
        note.is_some_and(|(_, at)| self.now() - at < A_NOTE)
    }

    pub fn say(&mut self, words: impl Into<String>) {
        self.note = Some((words.into(), self.now()));
    }

    pub fn anyone_at_work(&self) -> bool {
        let sessions = self.store.sessions.iter();
        sessions
            .filter(|session| session.parent.is_none())
            .any(|session| session.activity.is_busy())
    }

    pub fn is_behind_a_dialog(&self) -> bool {
        self.dialogs > 0
    }

    pub fn runs_the_service(&self) -> bool {
        self.connection.runs_the_service()
    }

    pub fn close(&self) {
        self.connection.close();
    }

    fn request(&mut self, request: ClientRequest) -> bool {
        let online = self.store.online();
        if online {
            self.connection.send(request);
        } else {
            self.say("The service is not available. Nothing was changed.");
        }
        online
    }

    pub fn keep(&self) {
        if let Some(data) = &self.data {
            let _ = self.saved.write(data);
        }
    }
}
