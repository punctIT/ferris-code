use std::io::Write;

use common::{ClientRequest, GitWork};

pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

pub fn describe(request: &ClientRequest) -> String {
    match request {
        ClientRequest::OpenSession(id) => format!("open session {}", id.0),
        ClientRequest::ReadEarlier { session, .. } => {
            format!("earlier messages of session {}", session.0)
        }
        ClientRequest::RenameSession { session, .. } => format!("rename session {}", session.0),
        ClientRequest::PinSession { session, pinned } => {
            let what = if *pinned { "pin" } else { "unpin" };
            format!("{what} session {}", session.0)
        }
        ClientRequest::DeleteSession(id) => format!("delete session {}", id.0),
        ClientRequest::Reply { session, ask, .. } => {
            format!("reply to question {} in session {}", ask.0, session.0)
        }
        ClientRequest::NewSession { kind, .. } => format!("new session, {kind:?}"),
        ClientRequest::TellTeam { session, .. } => format!("words for the team of {}", session.0),
        ClientRequest::SendPrompt {
            session,
            how,
            pictures,
            ..
        } => {
            let (session, model) = (session.0, &how.choice.model);
            match pictures.len() {
                0 => format!("prompt in session {session} for {model}"),
                shown => format!("prompt with {shown} pictures in session {session} for {model}"),
            }
        }
        ClientRequest::SendWaiting { session, .. } => {
            format!("send a waiting message now in session {}", session.0)
        }
        ClientRequest::DropWaiting { session, .. } => {
            format!("remove a waiting message from session {}", session.0)
        }
        ClientRequest::Retry { session, how, .. } => {
            format!(
                "try again in session {} with {}",
                session.0, how.choice.model
            )
        }
        ClientRequest::Compact { session, how, .. } => {
            format!("summarize session {} with {}", session.0, how.choice.model)
        }
        ClientRequest::StartAside { session, how, .. } => {
            let model = &how.choice.model;
            format!("side chat next to session {} for {model}", session.0)
        }
        ClientRequest::Interrupt(id) => format!("stop the answer in session {}", id.0),
        ClientRequest::Choose { session, choice } => {
            let (model, mode) = (&choice.model, choice.mode.label());
            format!("{model}, {mode} in session {}", session.0)
        }
        ClientRequest::UndoChanges { session, .. } => {
            format!("undo changes in session {}", session.0)
        }
        ClientRequest::StopProcess { process, .. } => format!("stop process {}", process.0),
        ClientRequest::PageSeen { session, page } => {
            let what = if page.is_ok() { "show" } else { "can't show" };
            format!("{what} the page of session {}", session.0)
        }
        ClientRequest::ReadFolder(path) => format!("read folder {path}"),
        ClientRequest::TrustFolder(path) => format!("trust folder {path}"),
        ClientRequest::DistrustFolder(path) => format!("stop trusting folder {path}"),
        ClientRequest::ReadWorkspaces => "read workspaces".into(),
        ClientRequest::ReadGit(folder) => format!("read git in {folder}"),
        ClientRequest::WorkInGit { folder, work } => {
            let what = match work {
                GitWork::Commit { .. } => "commit",
                GitWork::StartBranch(_) => "start a branch",
                GitWork::SwitchTo(_) => "switch branch",
                GitWork::Push => "push",
                GitWork::OpenPullRequest => "open a pull request",
            };
            format!("{what} in {folder}")
        }
        ClientRequest::ReadPrompts(_) => "read skills and agents".into(),
        ClientRequest::ReadFile { path, .. } => format!("read file {path}"),
        ClientRequest::SavePage { path, .. } => format!("save page {path}"),
        ClientRequest::ReadDesigns(_) => "read designs".into(),
        ClientRequest::PlaceDesign { path, .. } => format!("place design {path}"),
        ClientRequest::UpdateProvider(update) => format!("save provider {:?}", update.kind),
        ClientRequest::ForgetProviderKey(kind) => format!("remove the key of {kind:?}"),
        ClientRequest::SignInProvider { kind, step } => format!("sign in to {kind:?}: {step:?}"),
        ClientRequest::TestProvider(kind) => format!("test provider {kind:?}"),
        ClientRequest::SaveOwnProvider(_) => "save a provider of their own".into(),
        ClientRequest::RemoveOwnProvider(kind) => format!("remove provider {kind:?}"),
        ClientRequest::UpdateSearch(update) => format!("save the web search, {:?}", update.engine),
        ClientRequest::ForgetSearchKey(engine) => format!("remove the key of {engine:?}"),
        ClientRequest::LockCommands(on) => format!("lock commands: {on}"),
        ClientRequest::AllowAgentModels(allowed) => format!("models for agents: {allowed:?}"),
        ClientRequest::WatchReleases(on) => format!("watch for new versions: {on}"),
        ClientRequest::LookForRelease => "look for a new version".into(),
        ClientRequest::ReadUsage => "read usage".into(),
        ClientRequest::ReadMcpServers(_) => "read MCP servers".into(),
        ClientRequest::SaveMcpServer { .. } => "save an MCP server".into(),
        ClientRequest::RemoveMcpServer(name) => format!("remove MCP server {name}"),
        ClientRequest::SwitchMcpServer { name, on, .. } => {
            let how = if *on { "on" } else { "off" };
            format!("turn MCP server {name} {how}")
        }
        ClientRequest::StartMcpServer { name, .. } => format!("start MCP server {name}"),
        ClientRequest::SignInMcpServer { name, step, .. } => {
            format!("sign in to MCP server {name}: {step:?}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{McpDraft, McpPlace, ProviderKind, ProviderUpdate, SessionKind};

    #[test]
    fn keys_and_messages_never_reach_the_log() {
        let request = ClientRequest::UpdateProvider(ProviderUpdate {
            kind: ProviderKind::Anthropic,
            enabled: true,
            api_key: Some("sk-ant-secret".into()),
            base_url: "https://user:secret@example.com".into(),
        });
        assert_eq!(describe(&request), "save provider Anthropic");
        let request = ClientRequest::NewSession {
            kind: SessionKind::Chat,
            workspace: None,
            title: "my secret".into(),
        };
        assert_eq!(describe(&request), "new session, Chat");
        let request = ClientRequest::SaveMcpServer {
            folder: None,
            draft: McpDraft {
                instead_of: None,
                name: "notes".into(),
                place: McpPlace::Program("node --token secret".into()),
                key: Some("secret".into()),
                secrets: Vec::new(),
            },
        };
        assert_eq!(describe(&request), "save an MCP server");
    }
}
