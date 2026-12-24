use common::ClientRequest;

use crate::app::FerrisCodeApp;
use crate::state::composer::suggestions::AppCommand;
use crate::state::{Action, Pick, PreviewKind, SettingsPage, View};

impl FerrisCodeApp {
    pub(in crate::app::actions) fn action_of(&self, command: AppCommand) -> Option<Action> {
        let session = match self.state.view {
            View::Session(id) => self.store.session(id),
            View::NewSession | View::Workspaces => None,
        };
        Some(match command {
            AppCommand::New => Action::NewSession,
            AppCommand::Folder => Action::Browse(Pick::Workspace),
            AppCommand::Workspaces => Action::OpenWorkspaces,
            AppCommand::Rename => Action::AskToRename(session?.id),
            AppCommand::Pin => {
                let session = session?;
                Action::Pin {
                    session: session.id,
                    pinned: !session.pinned,
                }
            }
            AppCommand::Btw => Action::OpenAside,
            AppCommand::Team => Action::OpenPreview(PreviewKind::Team),
            AppCommand::Copy => {
                let open = self.store.open.as_ref();
                let open = open.filter(|open| Some(open.summary.id) == session.map(|s| s.id));
                Action::Copy(open?.as_markdown())
            }
            AppCommand::Compact => Action::Compact(session?.id),
            AppCommand::Delete => Action::AskToDelete(session?.id),
            AppCommand::Search => Action::ToggleSearch,
            AppCommand::Agents => Action::OpenSettings(Some(SettingsPage::Agents)),
            AppCommand::Skills => Action::OpenSettings(Some(SettingsPage::Skills)),
            AppCommand::Providers => Action::OpenSettings(Some(SettingsPage::Providers)),
            AppCommand::Mcp => Action::OpenSettings(Some(SettingsPage::McpServers)),
            AppCommand::Usage => Action::OpenSettings(Some(SettingsPage::Usage)),
            AppCommand::Settings => Action::OpenSettings(None),
        })
    }

    pub(in crate::app::actions) fn typed_command(&self) -> Option<AppCommand> {
        let prompts = self.store.prompts(self.state.folder(&self.store));
        AppCommand::typed(
            &self.state.composer.text,
            prompts,
            self.state.scope(&self.store),
        )
    }

    pub(in crate::app) fn read_prompts(&self) {
        let folder = self.state.folder(&self.store).map(str::to_owned);
        self.connection.send(ClientRequest::ReadPrompts(folder));
    }
}
