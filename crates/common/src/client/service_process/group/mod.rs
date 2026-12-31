#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing as system;
#[cfg(target_os = "windows")]
use windows as system;

#[cfg(test)]
pub use system::examples;
pub use system::{Group, lead, stay_unseen};
