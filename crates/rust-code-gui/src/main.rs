#![windows_subsystem = "windows"]

mod app;
mod connection;
mod mascot;
mod platform;
mod state;
mod ui;
mod views;

use std::process::ExitCode;

use platform::service_process;
use platform::single_instance::{self, Instance};

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(service_process::ROLE) {
        return service::run(service::Owner::App);
    }
    match single_instance::claim() {
        Instance::First(listener) => match app::launch::run(listener) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("rust-code: {err}");
                ExitCode::FAILURE
            }
        },
        Instance::Second => ExitCode::SUCCESS,
    }
}
