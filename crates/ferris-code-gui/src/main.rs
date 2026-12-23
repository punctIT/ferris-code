#![windows_subsystem = "windows"]

mod app;
mod connection;
mod mascot;
mod platform;
mod state;
mod ui;
mod views;

use std::process::ExitCode;

use platform::process::service_process;
use platform::process::single_instance::{self, Instance};

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(service_process::ROLE) {
        return service::run(service::Owner::App);
    }
    match single_instance::claim() {
        Instance::First(listener) => match app::launch::run(listener) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("ferris-code: {err}");
                ExitCode::FAILURE
            }
        },
        Instance::Second => ExitCode::SUCCESS,
    }
}
