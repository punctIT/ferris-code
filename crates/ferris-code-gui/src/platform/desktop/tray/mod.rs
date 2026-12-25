#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod windows_and_macos;

#[cfg(target_os = "linux")]
pub use linux::Tray;
#[cfg(not(target_os = "linux"))]
pub use windows_and_macos::Tray;

mod words {
    pub const NAME: &str = "ferris-code";
    pub const OPEN: &str = "Open ferris-code";
    pub const NEW: &str = "New session";
    pub const DESKTOP: &str = "Ferris on the desktop";
    pub const QUIT: &str = "Quit ferris-code";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Show,
    NewSession,
    DesktopFerris(bool),
    Quit,
}
