use common::{AskAbout, AskReply, Concern, Permission, ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::permission::Verdict;
use crate::tools::Report;
use crate::turn::step::Done;
use crate::turn::{Host, Progress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Yes {
    ByRule,
    Once,
    InSession,
    Always,
}

pub struct Card<'a, H> {
    call: ToolCall,
    shown: bool,
    host: &'a H,
}

impl<'a, H: Host> Card<'a, H> {
    pub fn new(kind: ToolKind, target: String, host: &'a H) -> Self {
        Self {
            call: ToolCall {
                kind,
                target,
                status: ToolStatus::Running,
                note: None,
                output: ToolOutput::None,
            },
            shown: false,
            host,
        }
    }

    pub fn show(&mut self, status: ToolStatus) {
        self.call.status = status;
        let call = self.call.clone();
        self.host.report(if self.shown {
            Progress::ToolChanged(call)
        } else {
            Progress::ToolStarted(call)
        });
        self.shown = true;
    }

    pub fn show_with(&mut self, status: ToolStatus, output: ToolOutput) {
        self.call.output = output;
        self.show(status);
    }

    pub fn give_up(&mut self, note: &str) {
        self.call.note = Some(note.into());
        self.show(ToolStatus::Denied);
    }

    pub fn show_output(&mut self, output: ToolOutput) {
        if self.call.output != output {
            self.call.output = output;
            self.show(self.call.status);
        }
    }

    pub async fn agree(
        &mut self,
        verdict: Verdict,
        target: String,
        preview: ToolOutput,
    ) -> Result<Yes, Done> {
        let concern = match verdict {
            Verdict::Fine => return Ok(Yes::ByRule),
            Verdict::Never(why) => {
                self.give_up("Not possible");
                return Err(Done::badly(why));
            }
            Verdict::Ask(concern) => concern,
        };
        let answer = self.ask(concern, target, preview).await;
        answer.map_err(|why| self.denied(why))
    }

    pub async fn ask(
        &mut self,
        concern: Concern,
        target: String,
        preview: ToolOutput,
    ) -> Result<Yes, Option<String>> {
        self.show(ToolStatus::Waiting);
        let about = AskAbout::Permission(Permission {
            kind: self.call.kind,
            target,
            concern,
            preview,
        });
        let why = match self.host.ask(about).await {
            AskReply::AllowOnce => return Ok(Yes::Once),
            AskReply::AllowInSession => return Ok(Yes::InSession),
            AskReply::AllowAlways => return Ok(Yes::Always),
            AskReply::Deny { why } => why,
            AskReply::Answer(why) => Some(why),
        };
        let why = why.map(|why| why.trim().to_owned());
        Err(why.filter(|why| !why.is_empty()))
    }

    fn denied(&mut self, why: Option<String>) -> Done {
        self.show(ToolStatus::Denied);
        let done = Done::badly(match why {
            Some(why) => format!("The user didn't allow this and said: {why}"),
            None => "The user didn't allow this. Don't try to get it another way.".into(),
        });
        Done {
            refused: true,
            ..done
        }
    }

    pub fn finish(mut self, report: Report) -> Done {
        self.call.note = report.note;
        self.call.output = report.output;
        self.show(if report.failed {
            ToolStatus::Failed
        } else {
            ToolStatus::Passed
        });
        Done {
            content: report.content,
            failed: report.failed,
            understood: true,
            refused: false,
            pictures: report.pictures,
        }
    }
}
