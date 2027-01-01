mod family;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
mod needs;
mod reach;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod surroundings;
#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod tests;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

pub use family::{Family, code, set_apart};
#[cfg(target_os = "linux")]
pub use linux::{Locked, Room, SIGNS, hides, is_possible, is_ready, start};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::{Locked, Room, SIGNS, hides, is_possible, is_ready, start};
pub use needs::{at_least, shares_localhost};
pub use reach::{LIMITS, Reach, SIGNS_OF_NO_INTERNET, Wish};
#[cfg(target_os = "windows")]
pub use windows::{Locked, Room, SIGNS, hides, is_possible, is_ready, start};

#[cfg(target_os = "linux")]
use linux::SYSTEM;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing::SYSTEM;
#[cfg(target_os = "windows")]
use windows::SYSTEM;

pub const FERRIS_FOLDER: &str = ".ferris";
