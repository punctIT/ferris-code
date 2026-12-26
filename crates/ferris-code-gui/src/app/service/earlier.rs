use common::Wanted;
use eframe::egui;

use crate::app::FerrisCodeApp;
use crate::state::EarlierWish;

impl FerrisCodeApp {
    pub(in crate::app) fn read_earlier_messages(&mut self, ctx: &egui::Context) {
        if let Some(session) = self.copying {
            match self.store.opened(session) {
                Some(open) if !open.is_whole() => {
                    let everything = EarlierWish::Read(Wanted::Everything);
                    self.state.earlier.add(session, everything);
                }
                open => {
                    if let Some(open) = open {
                        ctx.copy_text(open.as_markdown());
                    }
                    self.copying = None;
                }
            }
        }
        let wishes = self.state.earlier.take();
        if !self.store.online() {
            return;
        }
        for (session, wish) in wishes {
            let Some(open) = self.store.open_mut(session) else {
                continue;
            };
            match wish {
                EarlierWish::Read(wanted) => {
                    if let Some(request) = open.ask_for_earlier(wanted) {
                        self.connection.send(request);
                    }
                }
                EarlierWish::LetGoBefore(message) => open.let_go_before(message),
            }
        }
    }
}
