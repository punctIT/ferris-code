#[cfg(not(windows))]
mod missing;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use missing::Paper;
#[cfg(windows)]
pub use windows::Paper;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    #[cfg_attr(windows, expect(dead_code))]
    NoEngine,
    HasPassword,
    CantRead,
}
