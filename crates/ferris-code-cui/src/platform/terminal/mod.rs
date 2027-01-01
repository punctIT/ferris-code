#[cfg(not(target_os = "windows"))]
#[allow(unsafe_code)]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(target_os = "windows"))]
pub use unix::{backend, keep_its_size, watch_its_size};
#[cfg(target_os = "windows")]
pub use windows::{backend, keep_its_size, watch_its_size};
