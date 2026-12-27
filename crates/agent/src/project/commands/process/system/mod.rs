#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(target_os = "windows"))]
pub use unix::{Family, about_shell, code, in_folder, set_apart, shell, without_shell_noise};
#[cfg(target_os = "windows")]
pub use windows::{Family, about_shell, code, in_folder, set_apart, shell, without_shell_noise};
