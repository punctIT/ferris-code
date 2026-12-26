#[cfg(not(target_os = "windows"))]
mod others;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(target_os = "windows"))]
use others as system;
#[cfg(target_os = "windows")]
use windows as system;

pub use system::{COMMAND_LOCK, KEY_STORE};
