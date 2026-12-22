use std::io::Write;

use common::ClientRequest;

pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

pub fn describe(request: &ClientRequest) -> String {
    match request {
        ClientRequest::OpenSession(id) => format!("open session {}", id.0),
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
        ClientRequest::SendPrompt { session, how, .. } => {
            format!("prompt in session {} for {}", session.0, how.model)
        }
        ClientRequest::Retry { session, how, .. } => {
            format!("try again in session {} with {}", session.0, how.model)
        }
        ClientRequest::Compact { session, how, .. } => {
            format!("summarize session {} with {}", session.0, how.model)
        }
        ClientRequest::Interrupt(id) => format!("stop the answer in session {}", id.0),
        ClientRequest::SetMode { session, mode } => {
            format!("{} in session {}", mode.label(), session.0)
        }
        ClientRequest::UndoChanges { session, .. } => {
            format!("undo changes in session {}", session.0)
        }
        ClientRequest::StopProcess { process, .. } => format!("stop process {}", process.0),
        ClientRequest::ReadFolder(path) => format!("read folder {path}"),
        ClientRequest::TrustFolder(path) => format!("trust folder {path}"),
        ClientRequest::ReadPrompts(_) => "read skills and agents".into(),
        ClientRequest::ReadFile { path, .. } => format!("read file {path}"),
        ClientRequest::UpdateProvider(update) => format!("save provider {:?}", update.kind),
        ClientRequest::ForgetProviderKey(kind) => format!("remove the key of {kind:?}"),
        ClientRequest::TestProvider(kind) => format!("test provider {kind:?}"),
        ClientRequest::ReadUsage => "read usage".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{ProviderKind, ProviderUpdate, SessionKind};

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
    }
}
