use std::path::PathBuf;

use crate::Job;

pub const COMPILER_FLAGS: &[&str] = &[];

pub fn make(_: &Job<'_>) -> Result<Vec<PathBuf>, String> {
    Err("There is no installer for this system yet.".into())
}
