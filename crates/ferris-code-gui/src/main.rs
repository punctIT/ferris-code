#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod mascot;
mod platform;
mod state;
mod themes;
mod ui;
mod views;

use std::process::ExitCode;

use platform::process::service_process;
use platform::process::single_instance::{self, Instance};

fn main() -> ExitCode {
    let _ = common::data::keep_private();
    if std::env::args().nth(1).as_deref() == Some(service_process::ROLE) {
        let _group = service_process::lead();
        return service::run(service::Owner::App);
    }
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some(platform::web::ROLE) {
        return platform::web::helper::run();
    }
    match single_instance::claim() {
        Instance::First(listener) => match app::startup::run(listener) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("ferris-code: {err}");
                ExitCode::FAILURE
            }
        },
        Instance::Second => ExitCode::SUCCESS,
    }
}
