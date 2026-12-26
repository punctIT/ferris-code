use std::path::Path;

use crate::consent::PerFolder;
use crate::consent::allowed::Kind;

const LOCKED: &str = " in the project: ";

pub struct OlderLists {
    commands: PerFolder,
    sites: PerFolder,
    tools: PerFolder,
}

impl OlderLists {
    pub fn load(data: Option<&Path>) -> Self {
        Self {
            commands: PerFolder::allowed_commands(data),
            sites: PerFolder::allowed_sites(data),
            tools: PerFolder::allowed_tools(data),
        }
    }

    pub fn take(&mut self, folder: &str) -> Vec<(Kind, String)> {
        let commands = self.commands.forget(folder).into_iter();
        let commands = commands.map(|command| match command.strip_prefix(LOCKED) {
            Some(locked) => (Kind::LockedCommand, locked.to_owned()),
            None => (Kind::Command, command),
        });
        let sites = self.sites.forget(folder).into_iter();
        let tools = self.tools.forget(folder).into_iter();
        commands
            .chain(sites.map(|site| (Kind::Site, site)))
            .chain(tools.map(|tool| (Kind::Tool, tool)))
            .collect()
    }
}
