#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

#[cfg(not(windows))]
mod elsewhere;

#[cfg(all(test, windows))]
mod tests;

#[cfg(not(windows))]
pub use elsewhere::{Locked, is_ready, start};
#[cfg(windows)]
pub use windows::{Locked, is_ready, start};

pub const POSSIBLE: bool = cfg!(windows);
