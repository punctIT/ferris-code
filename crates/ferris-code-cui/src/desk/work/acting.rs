use common::{ClientRequest, SessionId, SessionKind};

use crate::desk::{Action, Command, Desk, Dialog};
use crate::platform::{clipboard, links};

impl Desk {
    pub fn act(&mut self, action: Action) -> Option<Dialog> {
        match action {
            Action::Run(command) => return self.run(command),
            Action::Ask(dialog) => return Some(dialog),
            Action::SetMode(mode) => return self.set_mode(mode),
            Action::NextMode if self.is_chat() => {}
            Action::NextMode => return self.set_mode(self.choice().mode.next()),
            Action::UseFullAuto => self.use_full_auto(),
            Action::SetKind(kind) => self.set_kind(kind),
            Action::SwapKind => self.swap_kind(),
            Action::NewSession => self.leave_session(),
            Action::Fold(name) => self.fold(name),
            Action::ShowAll(name) => self.show_all(name),
            Action::Open(id) => self.show_session(id),
            Action::LookInto(id) => self.look_into(id),
            Action::GoBack => self.go_back(),
            Action::Send(text) => self.send(text),
            Action::Reply {
                session,
                ask,
                reply,
            } => self.reply(session, ask, reply),
            Action::Interrupt => self.interrupt(),
            Action::Poke => self.ferris.poked = Some(self.now()),
            Action::Retry => self.retry(),
            Action::Undo(message) => {
                self.in_session(|session| ClientRequest::UndoChanges { session, message });
            }
            Action::Rename(session, title) => {
                self.request(ClientRequest::RenameSession { session, title });
            }
            Action::Delete(session) => {
                self.request(ClientRequest::DeleteSession(session));
            }
            Action::ChooseModel(model) => self.choose_model(model),
            Action::ChooseEffort(effort) => self.choose_effort(effort),
            Action::ShowThinking => self.show_thinking(),
            Action::Toggle(key) => {
                if !self.turned.remove(&key) {
                    self.turned.insert(key);
                }
                self.marks.block_changed(key);
            }
            Action::SendWaiting(message) => {
                self.in_session(|session| ClientRequest::SendWaiting { session, message });
            }
            Action::DropWaiting(message) => {
                self.in_session(|session| ClientRequest::DropWaiting { session, message });
            }
            Action::StopProcess(process) => {
                self.in_session(|session| ClientRequest::StopProcess { session, process });
            }
            Action::NewIn(folder) | Action::OpenFolder(folder) => self.open_folder(folder),
            Action::Trust(workspace) => self.trust(workspace),
            Action::LeaveFolder => self.leave_folder(),
            Action::SaveProvider(update) => {
                self.request(ClientRequest::UpdateProvider(update));
            }
            Action::ForgetKey(kind) => {
                self.request(ClientRequest::ForgetProviderKey(kind));
            }
            Action::TestProvider(kind) => {
                self.request(ClientRequest::TestProvider(kind));
            }
            Action::SignIn(kind, step) => {
                self.request(ClientRequest::SignInProvider { kind, step });
            }
            Action::SwitchServer(name, on) => self.switch_server(name, on),
            Action::StartServer(name) => self.start_server(name),
            Action::SignInServer(name) => self.sign_in_server(name),
            Action::OpenLink(link) => self.open_link(&link),
            Action::Copy(text) => self.copy(&text),
            Action::Say(words) => self.say(words),
        }
        None
    }

    fn run(&mut self, command: Command) -> Option<Dialog> {
        match command {
            Command::New => self.leave_session(),
            Command::Sessions => return Some(Dialog::Sessions),
            Command::Chat => self.set_kind(SessionKind::Chat),
            Command::Code => self.set_kind(SessionKind::Code),
            Command::Folder => return Some(Dialog::Folder),
            Command::Model => return Some(Dialog::Models),
            Command::Effort => return Some(Dialog::Efforts),
            Command::Thinking => self.turn_thinking(),
            Command::Mode | Command::Changes | Command::Team if self.is_chat() => {
                self.say("This is for code. A chat has no files.");
            }
            Command::Mode => return Some(Dialog::Modes),
            Command::Rename => {
                let session = self.session()?;
                return Some(Dialog::Rename(session.id, session.title.clone()));
            }
            Command::Pin => {
                let session = self.session()?;
                let (session, pinned) = (session.id, !session.pinned);
                self.request(ClientRequest::PinSession { session, pinned });
            }
            Command::Btw => self.open_aside(),
            Command::Team => return Some(Dialog::Team),
            Command::Copy => {
                let text = self.talk()?.as_markdown();
                self.copy(&text);
            }
            Command::Compact => self.compact(),
            Command::Changes => return Some(Dialog::Changes),
            Command::Delete => {
                let session = self.session()?;
                return Some(Dialog::Delete(session.id, session.title.clone()));
            }
            Command::Agents => return Some(Dialog::Agents),
            Command::Skills => return Some(Dialog::Skills),
            Command::Mcp => return Some(Dialog::Servers),
            Command::Providers => return Some(Dialog::Providers),
            Command::Usage => {
                self.request(ClientRequest::ReadUsage);
                return Some(Dialog::Usage);
            }
            Command::Theme => self.turn_light(),
            Command::Motion => self.turn_still(),
            Command::Help => return Some(Dialog::Help),
            Command::Quit => return Some(Dialog::Leave),
        }
        None
    }

    fn in_session(&mut self, request: impl FnOnce(SessionId) -> ClientRequest) {
        if let Some(session) = self.side.or(self.shown) {
            self.request(request(session));
        }
    }

    fn show_thinking(&mut self) {
        let Some(id) = self.side.or(self.shown) else {
            return;
        };
        if !self.shows_thinking.remove(&id) {
            self.shows_thinking.insert(id);
        }
        self.marks.whole_changed(id);
    }

    fn open_link(&mut self, link: &str) {
        if !links::open(link) {
            self.say(format!("This link could not be opened: {link}"));
        }
    }

    fn copy(&mut self, text: &str) {
        self.say(if clipboard::copy(text) {
            "Copied."
        } else {
            "Nothing was copied. The clipboard can't be reached."
        });
    }
}
