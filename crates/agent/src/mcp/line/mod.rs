mod address;
mod problem;
mod program;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use serde_json::Value;
use tokio::sync::{Notify, watch};

use crate::mcp::definition::Place;
use crate::mcp::line::address::Address;
use crate::mcp::line::program::Program;
use crate::mcp::login::Logins;
pub use address::encoded;
pub use problem::Problem;

pub struct Question<'a> {
    pub method: &'a str,
    pub params: Value,
    pub headers: Vec<(String, String)>,
    pub longest: Duration,
}

pub enum Line {
    Program(Program),
    Address(Address),
}

impl Line {
    pub fn open(
        place: &Place,
        folder: Option<&Path>,
        http: &Client,
        logins: &Logins,
    ) -> Result<Self, Problem> {
        match place {
            Place::Program { command, args, env } => {
                Program::start(command, args, env, folder).map(Self::Program)
            }
            Place::Address { url, headers } => {
                Address::new(url, headers, http, logins).map(Self::Address)
            }
            Place::Wrong(why) => Err(Problem::Other(why.clone())),
        }
    }

    pub async fn ask(&self, question: Question<'_>) -> Result<Value, Problem> {
        match self {
            Self::Program(program) => program.ask(question).await,
            Self::Address(address) => address.ask(question).await,
        }
    }

    pub async fn tell(&self, method: &str) -> Result<(), Problem> {
        match self {
            Self::Program(program) => {
                program.tell(method);
                Ok(())
            }
            Self::Address(address) => address.tell(method).await,
        }
    }

    pub fn agree_on(&self, version: &str) {
        if let Self::Address(address) = self {
            address.agree_on(version);
        }
    }

    pub fn start_over(&self) {
        if let Self::Address(address) = self {
            address.start_over();
        }
    }

    pub fn tools_changed(&self) -> Arc<Notify> {
        match self {
            Self::Program(program) => program.tools_changed(),
            Self::Address(address) => address.tools_changed(),
        }
    }

    pub fn is_program(&self) -> bool {
        matches!(self, Self::Program(_))
    }

    pub fn closed(&self) -> Option<watch::Receiver<bool>> {
        match self {
            Self::Program(program) => Some(program.closed()),
            Self::Address(_) => None,
        }
    }
}
