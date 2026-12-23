use common::{PermissionMode, Prompts, SessionKind};

use crate::state::composer::suggestions::typed::command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCommand {
    New,
    Folder,
    Workspaces,
    Rename,
    Pin,
    Copy,
    Compact,
    Delete,
    Search,
    Agents,
    Skills,
    Mcp,
    Providers,
    Usage,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub kind: SessionKind,
    pub in_session: bool,
    pub in_folder: bool,
    pub mode: PermissionMode,
}

impl AppCommand {
    const ALL: [Self; 15] = [
        Self::New,
        Self::Folder,
        Self::Workspaces,
        Self::Rename,
        Self::Pin,
        Self::Copy,
        Self::Compact,
        Self::Delete,
        Self::Search,
        Self::Agents,
        Self::Skills,
        Self::Mcp,
        Self::Providers,
        Self::Usage,
        Self::Settings,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Folder => "folder",
            Self::Workspaces => "workspaces",
            Self::Rename => "rename",
            Self::Pin => "pin",
            Self::Copy => "copy",
            Self::Compact => "compact",
            Self::Delete => "delete",
            Self::Search => "search",
            Self::Agents => "agents",
            Self::Skills => "skills",
            Self::Mcp => "mcp",
            Self::Providers => "providers",
            Self::Usage => "usage",
            Self::Settings => "settings",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::New => "Start a new session",
            Self::Folder => "Choose the folder to work in",
            Self::Workspaces => "See the folders you work in",
            Self::Rename => "Rename this session",
            Self::Pin => "Pin this session to the top, or unpin it",
            Self::Copy => "Copy the whole conversation",
            Self::Compact => "Summarize the conversation to make room for more",
            Self::Delete => "Delete this session",
            Self::Search => "Find a session",
            Self::Agents => "See your agents, choose their models and learn how to add one",
            Self::Skills => "See your skills and learn how to add one",
            Self::Mcp => "See your MCP servers and add one",
            Self::Providers => "Add a key and connect models",
            Self::Usage => "See what you used and what is left",
            Self::Settings => "Open settings",
        }
    }

    fn fits(self, scope: Scope) -> bool {
        match self {
            Self::New | Self::Rename | Self::Pin | Self::Copy | Self::Compact | Self::Delete => {
                scope.in_session
            }
            Self::Folder => !scope.in_session && scope.kind == SessionKind::Code,
            Self::Search
            | Self::Workspaces
            | Self::Agents
            | Self::Skills
            | Self::Mcp
            | Self::Providers
            | Self::Usage
            | Self::Settings => true,
        }
    }

    pub fn typed(text: &str, prompts: &Prompts, scope: Scope) -> Option<Self> {
        let name = command(text.trim_end())?;
        Self::offered(prompts, scope).find(|command| command.name() == name)
    }

    pub(super) fn offered(prompts: &Prompts, scope: Scope) -> impl Iterator<Item = Self> {
        let free = |command: &Self| {
            let mut skills = prompts.skills.iter();
            !skills.any(|skill| skill.name == command.name())
        };
        let commands = Self::ALL.into_iter();
        commands.filter(move |command| command.fits(scope) && free(command))
    }
}
