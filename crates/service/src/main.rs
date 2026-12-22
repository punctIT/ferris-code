mod git;
mod log;
mod mock;
mod server;

use std::io::ErrorKind;
use std::process::ExitCode;

use common::pipe;

fn main() -> ExitCode {
    let listener = match pipe::listen(&pipe::service()) {
        Ok(listener) => listener,
        Err(err) => {
            log::line(&match err.kind() {
                ErrorKind::AddrInUse | ErrorKind::PermissionDenied => {
                    "The service is already running.".to_owned()
                }
                _ => format!("The service can't start: {err}"),
            });
            return ExitCode::FAILURE;
        }
    };
    let version = env!("CARGO_PKG_VERSION");
    log::line(&format!("rust-code service {version} is running"));
    log::line("Keep it open while you use rust-code. Ctrl+C stops it.");
    server::serve(&listener);
    ExitCode::SUCCESS
}
