mod archive;
mod debian;
mod files;
mod needs;
mod portable;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::Job;

pub const COMPILER_FLAGS: &[&str] = &[];
const NAME: &str = "ferris-code";
const TERMINAL_NAME: &str = "ferris-code-cui";

pub fn make(job: &Job<'_>) -> Result<Vec<PathBuf>, String> {
    let kept = [
        debian::pack(job).map(|bytes| (debian::file(&job.product), bytes))?,
        portable::pack(job).map(|bytes| (portable::file(&job.product), bytes))?,
    ];
    let keep = |(name, bytes): (String, Vec<u8>)| {
        let to = job.to.join(name);
        fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
        Ok(to)
    };
    kept.into_iter().map(keep).collect()
}

fn read(file: &Path) -> Result<Vec<u8>, String> {
    fs::read(file).map_err(|e| format!("{}: {e}", file.display()))
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}
