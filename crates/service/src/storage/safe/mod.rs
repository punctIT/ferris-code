#[cfg(not(target_os = "linux"))]
mod always_open;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(not(target_os = "linux"))]
use always_open as system;
#[cfg(target_os = "linux")]
use linux as system;

pub use system::{open_to_read, open_to_save};
