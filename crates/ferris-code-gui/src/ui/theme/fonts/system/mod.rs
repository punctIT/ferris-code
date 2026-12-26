#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub(super) use linux::{MONO, SANS, SANS_MEDIUM, find};
#[cfg(target_os = "macos")]
pub(super) use macos::{MONO, SANS, SANS_MEDIUM, find};
#[cfg(target_os = "windows")]
pub(super) use windows::{MONO, SANS, SANS_MEDIUM, find};
