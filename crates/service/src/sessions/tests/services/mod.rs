mod managing_sessions;
mod mcp_servers;
mod own_provider;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod plan_sign_in;
mod releases;
mod spending;

use common::{ClientRequest, PermissionMode, ServerEvent, SessionId};

use crate::sessions::tests::{App, how};

impl App {
    fn until_ready(&self, id: &str) {
        let mut models = self.welcome.models.iter();
        if !models.any(|model| model.id == id && model.available) {
            self.until_offered(id, true);
        }
    }

    fn until_offered(&self, id: &str, offered: bool) {
        self.wait_for(|event| match event {
            ServerEvent::Models { models, .. } => {
                let usable = models.iter().any(|model| model.id == id && model.available);
                (usable == offered).then_some(())
            }
            _ => None,
        });
    }

    fn say_to(&self, session: SessionId, model: &str, text: &str) {
        let mut how = how(PermissionMode::AskBeforeEdits);
        how.choice.model = model.into();
        self.ask(ClientRequest::SendPrompt {
            session,
            text: text.into(),
            pictures: Vec::new(),
            how,
        });
    }
}
