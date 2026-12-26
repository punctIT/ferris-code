#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

use std::num::NonZero;
use std::thread::available_parallelism;

#[cfg(target_os = "linux")]
use linux::free_memory;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing::free_memory;
#[cfg(target_os = "windows")]
use windows::free_memory;

const FEWEST_AGENTS: u64 = 8;
const MOST_AGENTS: u64 = 64;
const FOR_AN_AGENT: u64 = 128 * 1024 * 1024;
const FEWEST_COMMANDS: usize = 4;

pub fn agents_at_once() -> usize {
    agents_in(free_memory())
}

fn agents_in(free: Option<u64>) -> usize {
    let room = free.map_or(FEWEST_AGENTS, |free| free / FOR_AN_AGENT);
    room.clamp(FEWEST_AGENTS, MOST_AGENTS) as usize
}

pub fn commands_at_once() -> usize {
    let cores = available_parallelism().map_or(FEWEST_COMMANDS, NonZero::get);
    cores.max(FEWEST_COMMANDS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_memory_says_how_many_agents_fit() {
        let gigabytes = |count: u64| Some(count * 1024 * 1024 * 1024);
        assert_eq!(agents_in(None), 8);
        assert_eq!(agents_in(gigabytes(0)), 8);
        assert_eq!(agents_in(gigabytes(4)), 32);
        assert_eq!(agents_in(gigabytes(8)), 64);
        assert_eq!(agents_in(gigabytes(500)), 64);
        assert!((8..=64).contains(&agents_at_once()));
        assert!(commands_at_once() >= FEWEST_COMMANDS);
        assert!(free_memory().is_none_or(|free| free > 0));
    }
}
