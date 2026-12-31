use std::path::Path;

use common::client::words::title_from;
use common::{AskId, AskReply, ClientRequest, HowToAnswer, SessionId, is_picture};

use crate::desk::{Action, Command, Desk};

const UNTITLED: &str = "Side chat";

impl Desk {
    fn how(&self) -> HowToAnswer {
        HowToAnswer {
            choice: self.choice(),
            agents: self.saved.agents.clone(),
        }
    }

    pub(super) fn send(&mut self, text: String) {
        let text = text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        let aside = Command::words_aside(&text, self.prompts(), self.scope());
        if let Some(words) = aside.map(str::to_owned) {
            self.start_aside(words);
        } else if let Some(command) = Command::typed(&text, self.prompts(), self.scope()) {
            self.wishes.push_back(Action::Run(command));
        } else if !self.store.online() {
            self.say("The service is not available. Your message is still here.");
            self.draft = Some(text);
        } else if let Some(side) = self.side {
            self.send_aside(side, text);
        } else if let Some(session) = self.shown {
            self.send_prompt(session, text);
        } else if self.waits_for_session.is_none() {
            self.request(ClientRequest::NewSession {
                kind: self.kind,
                workspace: self.place().cloned(),
                title: title_from(&text),
            });
            self.waits_for_session = Some(text);
        }
    }

    fn send_aside(&mut self, side: SessionId, text: String) {
        let Some(talk) = self.store.opened(side) else {
            return;
        };
        if talk.summary.aside && talk.is_busy() {
            self.say("Wait for the answer, then ask again.");
            self.draft = Some(text);
            return;
        }
        if talk.summary.aside && talk.messages.is_empty() {
            let title = title_from(&text);
            self.request(ClientRequest::RenameSession {
                session: side,
                title,
            });
        }
        self.send_prompt(side, text);
    }

    pub(super) fn send_prompt(&mut self, session: SessionId, text: String) {
        let pictures = pictures_in(&text);
        let how = self.how();
        self.request(ClientRequest::SendPrompt {
            session,
            text,
            pictures,
            how,
        });
    }

    pub(super) fn open_aside(&mut self) {
        let Some(session) = self.shown else {
            return;
        };
        match self.store.asides(session).first().map(|aside| aside.id) {
            Some(aside) => self.look_into(aside),
            None => self.start_aside(String::new()),
        }
    }

    fn start_aside(&mut self, text: String) {
        let Some(session) = self.shown else {
            return;
        };
        let title = match text.as_str() {
            "" => UNTITLED.to_owned(),
            text => title_from(text),
        };
        let how = self.how();
        self.request(ClientRequest::StartAside {
            session,
            title,
            text,
            how,
        });
    }

    pub(super) fn reply(&mut self, session: SessionId, ask: AskId, reply: AskReply) {
        let open = self.store.opened(session);
        let known = open.and_then(|open| open.asks.iter().find(|known| known.id == ask));
        let mode = known.and_then(|ask| ask.about.mode_after(&reply));
        if let Some(mode) = mode {
            self.knows_full_auto |= mode.never_asks();
        }
        self.request(ClientRequest::Reply {
            session,
            ask,
            reply,
        });
    }

    pub(super) fn interrupt(&mut self) {
        let talk = self.talk().filter(|talk| talk.is_busy());
        if let Some(session) = talk.map(|talk| talk.summary.id) {
            self.request(ClientRequest::Interrupt(session));
        }
    }

    pub(super) fn retry(&mut self) {
        let rests = self.open().filter(|open| !open.is_busy());
        if let Some(session) = rests.map(|open| open.summary.id) {
            let how = self.how();
            self.request(ClientRequest::Retry { session, how });
        }
    }

    pub(super) fn compact(&mut self) {
        match self.open() {
            Some(open) if open.is_busy() => self.say("Wait for the answer, then summarize."),
            Some(open) => {
                let session = open.summary.id;
                let how = self.how();
                self.request(ClientRequest::Compact { session, how });
            }
            None => {}
        }
    }
}

pub(in crate::desk) fn pictures_in(text: &str) -> Vec<String> {
    let mut pictures = Vec::new();
    let quoted = text.split('"').enumerate();
    for (i, part) in quoted {
        let whole = std::iter::once(part).filter(|_| i % 2 == 1);
        let words = part.split_whitespace().filter(|_| i % 2 == 0);
        for word in whole.chain(words) {
            let path = Path::new(word.trim_start_matches('@'));
            let is_one = path.is_absolute() && is_picture(path) && path.is_file();
            let path = path.display().to_string();
            if is_one && !pictures.contains(&path) {
                pictures.push(path);
            }
        }
    }
    pictures
}
