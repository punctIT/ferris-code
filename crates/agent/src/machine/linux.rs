use std::fs;

pub fn free_memory() -> Option<u64> {
    free_in(&fs::read_to_string("/proc/meminfo").ok()?)
}

fn free_in(table: &str) -> Option<u64> {
    let mut lines = table.lines();
    let free = lines.find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kilobytes: u64 = free.trim().strip_suffix(" kB")?.parse().ok()?;
    Some(kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_be_used_is_read_from_the_table() {
        let table = "MemTotal:       12214532 kB\nMemFree:          102400 kB\nMemAvailable:   10485760 kB\n";
        assert_eq!(free_in(table), Some(10 * 1024 * 1024 * 1024));
        assert_eq!(free_in("MemTotal: 5 kB"), None);
        assert!(free_memory().is_some_and(|free| free > 0));
    }
}
