use common::{AskAbout, AskReply, Question, ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::tools::UseSkill;
use crate::turn::step::{Desk, Done};
use crate::turn::{Host, Progress};

const DECIDE: &str =
    "The user lets you work on your own. Decide yourself, and say at the end what you decided.";

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) fn start_skill(&self, wanted: &UseSkill) -> Done {
        let Some(skill) = self.tools.skills.called_by_model(&wanted.name) else {
            return Done::unclear(format!("There is no skill named {}.", wanted.name));
        };
        let grants = &self.tools.kit.permissions.grants;
        let text = skill.start(&wanted.arguments, self.most_bytes, grants);
        self.host.report(Progress::ToolStarted(ToolCall {
            kind: ToolKind::Skill,
            target: skill.name.clone(),
            status: ToolStatus::Passed,
            note: None,
            output: ToolOutput::None,
        }));
        Done::well(text)
    }

    pub(in crate::turn::step) async fn ask(&self, question: Question) -> Done {
        if self.tools.kit.permissions.never_asks() {
            return Done::badly(DECIDE);
        }
        let mut call = ToolCall {
            kind: ToolKind::Ask,
            target: question.text.clone(),
            status: ToolStatus::Waiting,
            note: None,
            output: ToolOutput::None,
        };
        self.host.report(Progress::ToolStarted(call.clone()));
        let answer = match self.host.ask(AskAbout::Question(question)).await {
            AskReply::Answer(answer) => Some(answer.trim().to_owned()),
            AskReply::Deny { why } => why,
            AskReply::AllowOnce | AskReply::AllowInSession | AskReply::AllowAlways => {
                Some("Yes".into())
            }
        };
        let answer = answer.filter(|answer| !answer.is_empty());
        call.status = if answer.is_some() {
            ToolStatus::Passed
        } else {
            ToolStatus::Denied
        };
        if let Some(answer) = &answer {
            call.output = ToolOutput::Text(answer.lines().map(Into::into).collect());
        }
        self.host.report(Progress::ToolChanged(call));
        match answer {
            Some(answer) => Done::well(format!("The user answered: {answer}")),
            None => Done::badly(
                "The user didn't answer. Decide yourself, or stop and say what is missing.",
            ),
        }
    }
}
