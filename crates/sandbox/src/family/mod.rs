#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(target_os = "windows"))]
pub use unix::{Family, code, set_apart};
#[cfg(target_os = "windows")]
pub use windows::{Family, code, set_apart};
