mod consent;
mod mcp;
mod project;
mod providers;
mod releases;
mod search;
mod server;
mod sessions;
mod storage;

use std::io::{self, ErrorKind};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use common::connection::pipe;

use crate::server::Input;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Nobody,
    App,
}

pub fn run(owner: Owner) -> ExitCode {
    let listener = match pipe::listen(&pipe::service()) {
        Ok(listener) => listener,
        Err(err) => {
            storage::log::line(&match err.kind() {
                ErrorKind::AddrInUse | ErrorKind::PermissionDenied => {
                    "The service is already running.".to_owned()
                }
                _ => format!("The service can't start: {err}"),
            });
            return ExitCode::FAILURE;
        }
    };
    let version = env!("CARGO_PKG_VERSION");
    storage::log::line(&format!("ferris-code service {version} is running"));
    let (inputs, queue) = mpsc::channel();
    match owner {
        Owner::Nobody => {
            storage::log::line("Keep it open while you use ferris-code. Ctrl+C stops it.")
        }
        Owner::App => {
            let inputs = inputs.clone();
            thread::spawn(move || stop_with_the_app(&inputs));
        }
    }
    thread::spawn(move || server::serve(&listener, &inputs));
    match work(queue) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            storage::log::line(&format!("The service can't start: {err}"));
            ExitCode::FAILURE
        }
    }
}

fn stop_with_the_app(inputs: &Sender<Input>) {
    let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
    storage::log::line("ferris-code was closed");
    let _ = inputs.send(Input::Quit);
}

fn work(queue: Receiver<Input>) -> Result<(), String> {
    sessions::run(
        queue,
        sessions::Setup {
            folder: common::data::folder(),
            home: std::env::home_dir(),
            keys: Arc::new(storage::SystemKeys),
            pace: agent::turn::Pace::default(),
            plans_at: agent::provider::PlanSite::default(),
            releases_at: Some(agent::web::ReleaseSite::default()),
        },
    )
}
