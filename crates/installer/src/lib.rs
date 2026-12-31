mod cargo;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
mod product;
#[cfg(target_os = "windows")]
pub mod windows;

use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing as system;
#[cfg(target_os = "windows")]
use windows as system;

pub use cargo::{build, built};
pub use product::{MAKER, Product, SITE, Version};

pub struct Job<'a> {
    pub product: Product,
    pub project: &'a Path,
    pub app: &'a Path,
    pub terminal: &'a Path,
    pub to: &'a Path,
}

pub fn make(job: &Job<'_>) -> Result<Vec<PathBuf>, String> {
    system::make(job)
}
