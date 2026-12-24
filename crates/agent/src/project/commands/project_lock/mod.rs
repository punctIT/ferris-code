#[cfg(all(test, windows))]
mod tests;
#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

#[cfg(not(windows))]
pub use unsupported::{Locked, is_ready, start};
#[cfg(windows)]
pub use windows::{Locked, is_ready, start};

pub const POSSIBLE: bool = cfg!(windows);
