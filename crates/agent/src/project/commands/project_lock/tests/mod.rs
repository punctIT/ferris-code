#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;
use std::time::Duration;

use common::ProcessStatus;
use tokio::runtime::Builder;
use tokio::time::timeout;

use crate::project::commands::{Reach, Running};

pub const PATIENCE: Duration = Duration::from_secs(40);

fn run(text: &str, folder: &Path) -> (i32, String) {
    finish(&Running::start(text, folder, Reach::Project).unwrap())
}

fn finish(running: &Running) -> (i32, String) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let ended = runtime.block_on(async { timeout(PATIENCE, running.ended()).await });
    ended.expect("the command never ended");
    let ProcessStatus::Exited(code) = running.status() else {
        panic!("it didn't end by itself");
    };
    (code, running.shortened(4000))
}

fn stop_once_it_writes(text: &str, folder: &Path) {
    let running = Running::start(text, folder, Reach::Project).unwrap();
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let mut news = running.news();
        while running.last_lines(5).is_empty() {
            timeout(PATIENCE, news.changed()).await.unwrap().unwrap();
        }
        running.stop();
        timeout(Duration::from_secs(5), running.ended())
            .await
            .unwrap();
    });
    assert_eq!(running.status(), ProcessStatus::Stopped);
}
