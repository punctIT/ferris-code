#[cfg(any(target_os = "windows", target_os = "linux"))]
mod fingerprint;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod tests;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::{Locked, SIGNS, is_possible, is_ready, start};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::{Locked, SIGNS, is_possible, is_ready, start};
#[cfg(target_os = "windows")]
pub use windows::{Locked, SIGNS, is_possible, is_ready, start};
