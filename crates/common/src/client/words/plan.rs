use crate::AskReply;

pub const TITLE: &str = "Start with this plan?";
pub const NOTE: &str = "Nothing has changed yet.";
pub const OWN_WORDS: &str = "No, and say what to change";
pub const OPTIONS: [&str; 4] = [
    "Yes, and ask me before each edit",
    "Yes, and accept every edit",
    "Yes, and never ask me, not even for commands",
    "No, keep planning",
];

pub fn reply(option: usize) -> AskReply {
    match option {
        0 => AskReply::AllowOnce,
        1 => AskReply::AllowInSession,
        2 => AskReply::AllowAlways,
        _ => AskReply::Deny { why: None },
    }
}

#[cfg(test)]
mod tests {
    use crate::{AskAbout, PermissionMode};

    use super::*;

    #[test]
    fn each_answer_leads_to_the_mode_it_names() {
        let mode = |option| AskAbout::Plan.mode_after(&reply(option));
        assert_eq!(mode(0), Some(PermissionMode::AskBeforeEdits));
        assert_eq!(mode(1), Some(PermissionMode::AutoAcceptEdits));
        assert_eq!(mode(2), Some(PermissionMode::FullAuto));
        assert_eq!(mode(3), None);
        let words = AskReply::Deny {
            why: Some("smaller".into()),
        };
        assert_eq!(AskAbout::Plan.mode_after(&words), None);
    }
}
