use std::io::Write;

use common::ClientRequest;

pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

pub fn describe(request: &ClientRequest) -> String {
    match request {
        ClientRequest::OpenSession(id) => format!("open session {}", id.0),
        ClientRequest::NewSession { title, .. } => format!("new session “{title}”"),
        ClientRequest::SendPrompt { session, model, .. } => {
            format!("prompt in session {} for {model}", session.0)
        }
        ClientRequest::Interrupt(id) => format!("stop the answer in session {}", id.0),
        ClientRequest::StopProcess { process, .. } => format!("stop process {}", process.0),
        ClientRequest::ReadFolder(path) => format!("read folder {path}"),
        ClientRequest::ReadFile { path, .. } => format!("read file {path}"),
        ClientRequest::UpdateProvider(update) => format!("save provider {:?}", update.kind),
        ClientRequest::ForgetProviderKey(kind) => format!("remove the key of {kind:?}"),
        ClientRequest::TestProvider(kind) => format!("test provider {kind:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{ProviderKind, ProviderUpdate};

    #[test]
    fn keys_never_reach_the_log() {
        let request = ClientRequest::UpdateProvider(ProviderUpdate {
            kind: ProviderKind::Anthropic,
            enabled: true,
            api_key: Some("sk-ant-secret".into()),
            base_url: "https://user:secret@example.com".into(),
        });
        assert_eq!(describe(&request), "save provider Anthropic");
    }
}
