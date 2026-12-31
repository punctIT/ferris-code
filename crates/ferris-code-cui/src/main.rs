mod app;
mod desk;
mod dialogs;
mod ferris;
mod look;
mod panels;
mod pixels;
mod platform;
#[cfg(test)]
mod samples;
mod stage;
mod text;

use std::process::ExitCode;

use common::client::service_process;

fn main() -> ExitCode {
    let _ = common::data::keep_private();
    if std::env::args().nth(1).as_deref() == Some(service_process::ROLE) {
        let _group = service_process::lead();
        return service::run(service::Owner::App);
    }
    match app::run(app::asked_folder()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("ferris-code: {why}");
            ExitCode::FAILURE
        }
    }
}
