#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use agent::web::{ReleaseSite, is_newer};
use common::{Lookup, Release, ReleaseInfo};
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "releases.toml";
const A_DAY: Duration = Duration::from_secs(24 * 3600);
const AN_HOUR: Duration = Duration::from_secs(3600);
const AFTER_THE_START: Duration = Duration::from_secs(4);
const THIS: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    watched: bool,
    looked_at: u64,
    latest: Option<Release>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            watched: true,
            looked_at: 0,
            latest: None,
        }
    }
}

pub struct Releases {
    site: Option<ReleaseSite>,
    file: SavedFile<Saved>,
    saved: Saved,
    lookup: Lookup,
    next: Instant,
}

fn seconds_now() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_secs()
}

impl Releases {
    pub fn load(data: Option<&Path>, site: Option<ReleaseSite>) -> Self {
        let file = SavedFile::<Saved>::new(data, FILE);
        let saved = file.read();
        let passed = Duration::from_secs(seconds_now().saturating_sub(saved.looked_at));
        let left = A_DAY.saturating_sub(passed).max(AFTER_THE_START);
        let lookup = match saved.looked_at {
            0 => Lookup::Never,
            _ => Lookup::Done,
        };
        Self {
            site,
            file,
            saved,
            lookup,
            next: Instant::now() + left,
        }
    }

    pub fn info(&self) -> ReleaseInfo {
        let latest = self.saved.latest.as_ref();
        ReleaseInfo {
            watched: self.saved.watched,
            lookup: self.lookup.clone(),
            newer: latest.filter(|r| is_newer(&r.version, THIS)).cloned(),
        }
    }

    pub fn next_look(&self) -> Option<Instant> {
        let waits = self.saved.watched && self.site.is_some() && self.lookup != Lookup::Running;
        waits.then_some(self.next)
    }

    pub fn watch(&mut self, on: bool) {
        self.saved.watched = on;
        self.file.write(&self.saved);
    }

    pub fn look(&mut self) -> Option<ReleaseSite> {
        if self.lookup == Lookup::Running {
            return None;
        }
        let site = self.site.clone()?;
        self.lookup = Lookup::Running;
        Some(site)
    }

    pub fn looked(&mut self, found: Result<Option<Release>, String>) {
        let wait = match found {
            Ok(latest) => {
                self.saved.latest = latest;
                self.saved.looked_at = seconds_now();
                self.file.write(&self.saved);
                self.lookup = Lookup::Done;
                A_DAY
            }
            Err(problem) => {
                self.lookup = Lookup::Failed(problem);
                AN_HOUR
            }
        };
        self.next = Instant::now() + wait;
    }
}
