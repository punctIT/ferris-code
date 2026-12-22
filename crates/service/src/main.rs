mod git;
mod log;
mod mock;
mod server;

use std::io::ErrorKind;
use std::net::TcpListener;
use std::process::ExitCode;

use common::wire;

fn main() -> ExitCode {
    let address = wire::address();
    let listener = match TcpListener::bind(address) {
        Ok(listener) => listener,
        Err(err) if err.kind() == ErrorKind::AddrInUse => {
            log::line(&format!(
                "{address} is taken. The service may already be running."
            ));
            return ExitCode::FAILURE;
        }
        Err(err) => {
            log::line(&format!("Can't listen on {address}: {err}"));
            return ExitCode::FAILURE;
        }
    };
    let version = env!("CARGO_PKG_VERSION");
    log::line(&format!(
        "rust-code service {version}, listening on {address}"
    ));
    log::line("Keep it open while you use rust-code. Ctrl+C stops it.");
    server::serve(&listener);
    ExitCode::SUCCESS
}
