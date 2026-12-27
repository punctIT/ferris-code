#[cfg(any(target_os = "windows", target_os = "linux"))]
mod fingerprint;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
mod needs;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod surroundings;
#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod tests;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

use crate::project::commands::Reach;

#[cfg(target_os = "linux")]
pub use linux::{Locked, Room, SIGNS, SYSTEM, hides, is_possible, is_ready, start};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::{Locked, Room, SIGNS, SYSTEM, hides, is_possible, is_ready, start};
pub use needs::at_least;
#[cfg(target_os = "windows")]
pub use windows::{Locked, Room, SIGNS, SYSTEM, hides, is_possible, is_ready, start};

pub const SIGNS_OF_NO_INTERNET: [&str; 12] = [
    "could not resolve",
    "couldn't resolve",
    "could not be resolved",
    "dns error",
    "eai_again",
    "enetunreach",
    "enotfound",
    "failed to lookup address",
    "getaddrinfo",
    "name or service not known",
    "name resolution",
    "network is unreachable",
];

pub const LIMITS: &str = "[This ran in a sandbox: no internet, no writing outside the project or in .git, and the user's other files hidden. If that is why it failed, the command is fine: run the same one again with needs.]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wish {
    pub needs: Reach,
    pub tried: String,
}
