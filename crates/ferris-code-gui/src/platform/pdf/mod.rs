#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod tests;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::Paper;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub use missing::Paper;
#[cfg(target_os = "windows")]
pub use windows::Paper;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    #[cfg_attr(target_os = "windows", expect(dead_code))]
    NoEngine,
    HasPassword,
    CantRead,
}
