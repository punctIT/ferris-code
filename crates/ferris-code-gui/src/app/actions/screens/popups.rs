use common::MessageId;

use crate::app::FerrisCodeApp;
use crate::state::{Dialog, McpPage, SettingsPage};

impl FerrisCodeApp {
    pub(in crate::app::actions) fn ask_to_undo(&mut self, message: MessageId) {
        let open = self.store.open.as_ref();
        self.state.dialog =
            open.and_then(|open| Dialog::undo(open.summary.id, &open.details, message));
    }

    pub(in crate::app::actions) fn turn_search(&mut self) {
        let search = &mut self.state.search;
        search.open = !search.open;
        if search.open {
            search.query.clear();
            search.selected = 0;
            search.focus = true;
        }
    }

    pub(in crate::app::actions) fn open_settings(&mut self, page: Option<SettingsPage>) {
        let tab = self.state.providers_tab(&self.store);
        let settings = &mut self.state.settings;
        settings.open = true;
        settings.usage_read = None;
        if let Some(page) = page {
            settings.page = page;
            settings.back();
            settings.tab = tab;
        }
        if self.state.settings.page.shows_prompts() {
            self.read_prompts();
        } else if self.state.settings.page == SettingsPage::McpServers {
            self.read_servers();
        }
    }

    pub(in crate::app::actions) fn show_mcp(&mut self, page: McpPage) {
        self.open_settings(Some(SettingsPage::McpServers));
        self.state.settings.mcp = page;
    }
}
