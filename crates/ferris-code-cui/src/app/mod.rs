mod bars;
mod edge;
mod link;
mod motion;
mod rooms;
#[cfg(test)]
mod tests;
mod window;

use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::Duration;
use std::{env, io};

use appcui::system::App;
use common::client::Connection;
use common::client::service_process::ServiceProcess;
use common::connection::pipe;
use common::data;

use crate::desk::{Desk, Shared};
use crate::look::{self, colors, theme};
use crate::platform::{folders, terminal};

pub use window::does;

use window::Main;

pub fn run(folder: Option<String>) -> io::Result<()> {
    let (ring, bell) = channel();
    let resized = ring.clone();
    terminal::watch_its_size(move || {
        let _ = resized.send(Duration::ZERO);
    });
    let wake = Box::new(move |within| {
        let _ = ring.send(within);
    });
    let service = ServiceProcess::of_this_app();
    let connection = Connection::open(pipe::service(), service, wake);
    let folder = folder.or_else(folders::started_in);
    let desk = Shared::new(Desk::new(connection, data::folder(), folder));
    look::show(desk.read().saved.light);
    let shown = desk.clone();
    let app = App::main_window(move || Main::new(shown, Some(bell)))
        .title("ferris-code")
        .backend(terminal::backend())
        .theme(theme(colors()))
        .app_bar()
        .command_bar()
        .restore_screen(true);
    let outcome = app.run();
    desk.read().close();
    outcome.map_err(|error| io::Error::other(format!("{:?}", error.kind)))
}

#[cfg(test)]
pub fn window(desk: Shared) -> Main {
    Main::new(desk, None)
}

pub fn asked_folder() -> Option<String> {
    let folder = env::args_os().nth(1).map(PathBuf::from)?;
    let folder = std::path::absolute(folder).ok()?;
    Some(folder.display().to_string())
}
