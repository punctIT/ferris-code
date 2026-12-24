use std::fmt;
use std::time::Duration;

use crate::mcp::connection::messages::Refusal;

#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    Refused(Refusal),
    NoAnswer(Duration),
    Closed(Vec<String>),
    Unreachable,
    NotAllowed { with_key: bool },
    SignInNeeded,
    NewTalkNeeded,
    Status(u16),
    Other(String),
}

impl Problem {
    pub fn details(&self) -> &[String] {
        match self {
            Self::Closed(words) => words,
            _ => &[],
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) if refusal.message.is_empty() => {
                write!(f, "It answered with error {}.", refusal.code)
            }
            Self::Refused(refusal) => {
                let message = refusal.message.trim_end_matches('.');
                write!(f, "It answered: {message}.")
            }
            Self::NoAnswer(longest) => {
                write!(f, "It didn't answer in {} seconds.", longest.as_secs())
            }
            Self::Closed(_) => f.write_str("It stopped by itself."),
            Self::Unreachable => {
                f.write_str("It can't be reached. Check the address and your connection.")
            }
            Self::NotAllowed { with_key: true } => f.write_str("It doesn't accept the key."),
            Self::NotAllowed { with_key: false } => f.write_str("It needs a key."),
            Self::SignInNeeded => {
                f.write_str("It needs the user to sign in, in Settings under MCP servers.")
            }
            Self::NewTalkNeeded => f.write_str("It forgot the connection."),
            Self::Status(404) => f.write_str("There is no MCP server at this address."),
            Self::Status(status) => write!(f, "It answered with error {status}."),
            Self::Other(why) => f.write_str(why),
        }
    }
}
