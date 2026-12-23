use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};

pub fn slashes(path: &Path) -> String {
    let parts = path.components().map(|part| part.as_os_str());
    let parts: Vec<_> = parts.map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

pub fn real(path: &Path) -> Option<PathBuf> {
    if let Ok(real) = fs::canonicalize(path) {
        return Some(real);
    }
    let mut missing = Vec::new();
    let mut above = path;
    loop {
        missing.push(above.file_name()?);
        above = above.parent()?;
        if let Ok(mut real) = fs::canonicalize(above) {
            real.extend(missing.into_iter().rev());
            return Some(real);
        }
    }
}

fn disk(path: &Path) -> Option<Prefix<'_>> {
    match path.components().next() {
        Some(Component::Prefix(prefix)) => Some(prefix.kind()),
        _ => None,
    }
}

pub fn same_disk(path: &Path, root: &Path) -> bool {
    match (disk(path), disk(root)) {
        (Some(Prefix::Disk(_)), _) => true,
        (theirs, ours) => theirs == ours,
    }
}

pub fn plain(path: &Path) -> PathBuf {
    let mut parts = path.components();
    let start = match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(letter) => format!("{}:", letter as char),
            Prefix::VerbatimUNC(server, share) => format!(
                r"\\{}\{}",
                server.to_string_lossy(),
                share.to_string_lossy()
            ),
            _ => return path.to_owned(),
        },
        _ => return path.to_owned(),
    };
    let mut plain = start;
    for part in parts {
        match part {
            Component::RootDir => plain.push('\\'),
            part => {
                if !plain.ends_with('\\') {
                    plain.push('\\');
                }
                plain += &part.as_os_str().to_string_lossy();
            }
        }
    }
    PathBuf::from(plain)
}
