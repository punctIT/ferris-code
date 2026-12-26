mod hub;
mod session;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use agent::provider::PlanSite;
use agent::turn::Pace;
use agent::web::ReleaseSite;

use crate::server::Input;
use crate::sessions::hub::{Hub, News};
use crate::storage::Keys;

pub struct Setup {
    pub folder: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub keys: Arc<dyn Keys>,
    pub pace: Pace,
    pub plans_at: PlanSite,
    pub releases_at: Option<ReleaseSite>,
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
