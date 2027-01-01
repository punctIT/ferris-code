mod links;
#[cfg(target_os = "linux")]
mod linux;
mod running;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;
use std::time::Duration;

use crate::Reach;
#[cfg(target_os = "linux")]
pub use linux::link;
use running::Running;
#[cfg(target_os = "windows")]
pub use windows::link;

const PATIENCE: Duration = Duration::from_secs(40);

pub fn run(text: &str, folder: &Path) -> (i32, String) {
    Running::start(text, folder, Reach::Project)
        .unwrap()
        .finish()
}

fn stop_once_it_writes(text: &str, folder: &Path) {
    let running = Running::start(text, folder, Reach::Project).unwrap();
    running.until_it_writes();
    running.stop();
    assert!(running.falls_silent());
    running.finish();
}
