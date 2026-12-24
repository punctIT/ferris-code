use common::{ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::tools::TellAgent;
use crate::turn::step::{Desk, Done};
use crate::turn::{Host, Progress};

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) fn write_to_agent(&self, message: &TellAgent) -> Done {
        let mail = self.tools.mail();
        let sent = mail.write(&message.to, &message.text, message.needs_answer);
        let (status, target) = match &sent {
            Ok(sent) => (ToolStatus::Passed, sent.letter.to.name()),
            Err(_) => (ToolStatus::Failed, &*message.to),
        };
        self.host.report(Progress::ToolStarted(ToolCall {
            kind: ToolKind::Message,
            target: target.to_owned(),
            status,
            note: None,
            output: ToolOutput::Markdown(message.text.trim().to_owned()),
        }));
        match sent {
            Ok(sent) => {
                self.host.report(Progress::Wrote(sent.letter));
                Done::well(sent.what_happens)
            }
            Err(why) => Done::badly(why),
        }
    }
}
