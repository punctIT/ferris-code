mod command_line;
mod file;
mod variables;

use std::collections::BTreeMap;

use common::Origin;
use sha2::{Digest, Sha256};

use crate::provider::Key;
pub use command_line::{command_line, words};
pub use file::{in_project, in_text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    pub origin: Origin,
    pub place: Place,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    Program {
        command: String,
        args: Vec<String>,
        env: BTreeMap<String, Key>,
    },
    Address {
        url: String,
        headers: BTreeMap<String, Key>,
    },
    Wrong(String),
}

impl Definition {
    pub fn shown(&self) -> String {
        match &self.place {
            Place::Program { command, args, .. } => command_line(command, args),
            Place::Address { url, .. } => url.clone(),
            Place::Wrong(why) => why.clone(),
        }
    }

    pub fn whole(&self) -> String {
        let mut text = format!("{}\n{}", self.name, self.shown());
        match &self.place {
            Place::Program { env, .. } => {
                for (name, value) in env {
                    text += &format!("\n{name}={}", value.reveal());
                }
            }
            Place::Address { headers, .. } => {
                for (name, value) in headers {
                    text += &format!("\n{name}: {}", value.reveal());
                }
            }
            Place::Wrong(_) => {}
        }
        text
    }

    pub fn mark(&self) -> String {
        mark_of(&self.whole())
    }

    pub(super) fn ready(&self) -> Place {
        let filled = |values: &BTreeMap<String, Key>| {
            let values = values.iter();
            let values = values.map(|(name, value)| {
                let value = variables::fill(value.reveal());
                (name.clone(), Key::new(&value))
            });
            values.collect()
        };
        match &self.place {
            Place::Program { command, args, env } => Place::Program {
                command: variables::fill(command),
                args: args.iter().map(|arg| variables::fill(arg)).collect(),
                env: filled(env),
            },
            Place::Address { url, headers } => Place::Address {
                url: variables::fill(url),
                headers: filled(headers),
            },
            Place::Wrong(why) => Place::Wrong(why.clone()),
        }
    }
}

pub fn mark_of(whole: &str) -> String {
    let sum = Sha256::digest(whole.as_bytes());
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(env: &[(&str, &str)]) -> Definition {
        let env = env.iter();
        Definition {
            name: "notes".into(),
            origin: Origin::Project,
            place: Place::Program {
                command: "node".into(),
                args: vec!["my server.js".into(), "--all".into()],
                env: env.map(|(n, v)| (n.to_string(), Key::new(v))).collect(),
            },
        }
    }

    #[test]
    fn what_is_approved_is_the_whole_definition() {
        let one = program(&[("TOKEN", "${TOKEN}")]);
        assert_eq!(
            one.whole(),
            "notes\nnode \"my server.js\" --all\nTOKEN=${TOKEN}"
        );
        assert_eq!(one.mark(), program(&[("TOKEN", "${TOKEN}")]).mark());
        assert_ne!(one.mark(), program(&[]).mark());
        assert_ne!(one.mark(), program(&[("TOKEN", "other")]).mark());
        assert_eq!(one.mark().len(), 64);
    }

    #[test]
    fn a_secret_never_shows_up_in_debug_output() {
        let shown = format!("{:?}", program(&[("TOKEN", "hunter2")]));
        assert!(shown.contains("TOKEN") && !shown.contains("hunter2"));
    }
}
