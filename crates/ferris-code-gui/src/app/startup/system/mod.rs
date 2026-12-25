#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::{prepare_graphics, prepare_windows, shows_through};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::{prepare_graphics, prepare_windows, shows_through};
#[cfg(target_os = "windows")]
pub use windows::{prepare_graphics, prepare_windows, shows_through};
