mod archive;
mod hub;
mod session;
mod wording;

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use agent::turn::Pace;

use crate::server::Input;
use crate::sessions::hub::{Hub, News};
use crate::storage::Keys;

pub struct Setup {
    pub folder: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub keys: Arc<dyn Keys>,
    pub pace: Pace,
}

pub fn run(queue: Receiver<Input>, setup: Setup) -> Result<(), String> {
    let (tell, news) = mpsc::channel();
    let hub = Hub::new(setup, tell.clone())?;
    thread::spawn(move || {
        for input in queue {
            if tell.send(News::Input(input)).is_err() {
                break;
            }
        }
    });
    hub.run(&news);
    Ok(())
}
