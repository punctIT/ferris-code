pub(crate) mod callback_page;
pub(crate) mod one_time_secrets;
pub(crate) mod token_answers;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) const LONGEST_VISIT: Duration = Duration::from_secs(5 * 60);
pub(crate) const TOO_LATE: &str = "You didn't finish signing in. Try again.";
pub(crate) const NO_DOORWAY: &str = "The answer of the browser can't be received on this computer.";

pub(crate) fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

pub trait PassKeeper: Send + Sync {
    fn read(&self, name: &str) -> Option<String>;
    fn keep(&self, name: &str, pass: &str);
    fn forget(&self, name: &str);
}
