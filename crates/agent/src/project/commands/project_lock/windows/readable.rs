use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::project::commands::project_lock::windows::access::rights::{
    let_pass, let_read, let_read_new_ones, lets_read,
};
use crate::project::commands::project_lock::windows::access::sid::Sid;

const ENOUGH_PARTS: usize = 256;
const MOST_THREADS: usize = 8;
const TOOLCHAINS: &str = "toolchains";
const PARTS_OF_A_TOOLCHAIN: [&str; 4] = ["bin", "etc", "lib", "libexec"];

pub fn are_readable(who: &Sid, tools: &[PathBuf]) -> bool {
    tools.iter().map(|tool| Places::of(tool)).all(|places| {
        let mut all = places.whole.iter().chain(&places.around);
        all.all(|place| lets_read(who, place).unwrap_or(true))
    })
}

pub fn let_read_tools(who: &Sid, tools: &[PathBuf]) {
    let is_new = |place: &PathBuf| !lets_read(who, place).unwrap_or(true);
    let (mut parts, mut around) = (Vec::new(), Vec::new());
    for places in tools.iter().map(|tool| Places::of(tool)) {
        parts.extend(places.whole.into_iter().filter(is_new));
        around.extend(places.around.into_iter().filter(is_new));
    }
    let mut next = 0;
    while next < parts.len() && parts.len() < ENOUGH_PARTS {
        let inside = if is_real_folder(&parts[next]) {
            inside(&parts[next])
        } else {
            Vec::new()
        };
        if inside.is_empty() {
            next += 1;
        } else {
            around.push(parts.swap_remove(next));
            parts.extend(inside);
        }
    }
    let threads = thread::available_parallelism().map_or(1, |count| count.get() / 2);
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..threads.clamp(1, MOST_THREADS).min(parts.len()) {
            scope.spawn(|| {
                while let Some(part) = parts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let _ = let_read(who, part);
                }
            });
        }
    });
    for folder in around.iter().rev() {
        let _ = let_read_new_ones(who, folder);
    }
}

pub fn let_reach<'a>(who: &Sid, home: &Path, places: impl Iterator<Item = &'a Path>) {
    let mut known: Vec<&Path> = Vec::new();
    for place in places {
        for above in place.ancestors().skip(1) {
            if !above.starts_with(home) || known.contains(&above) {
                break;
            }
            let _ = let_pass(who, above);
            known.push(above);
        }
    }
}

struct Places {
    whole: Vec<PathBuf>,
    around: Vec<PathBuf>,
}

impl Places {
    fn of(tool: &Path) -> Self {
        let tool = tool.to_owned();
        if tool.file_name().is_none_or(|name| name != TOOLCHAINS) {
            return Self {
                whole: vec![tool],
                around: Vec::new(),
            };
        }
        let mut toolchains = inside(&tool);
        toolchains.retain(|place| is_real_folder(place));
        let parts = toolchains.iter().flat_map(|toolchain| {
            let parts = PARTS_OF_A_TOOLCHAIN.map(|part| toolchain.join(part));
            parts.into_iter().filter(|part| part.exists())
        });
        let whole = parts.collect();
        toolchains.insert(0, tool);
        Self {
            whole,
            around: toolchains,
        }
    }
}

fn is_real_folder(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|known| known.is_dir())
}

fn inside(folder: &Path) -> Vec<PathBuf> {
    let found = fs::read_dir(folder).into_iter().flatten().flatten();
    found.map(|found| found.path()).collect()
}
