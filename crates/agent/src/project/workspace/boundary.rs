use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::project::workspace::paths::{plain, real, same_disk, slashes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Boundary {
    root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub path: PathBuf,
    pub inside: bool,
}

impl Boundary {
    pub fn new(folder: &Path) -> io::Result<Self> {
        let root = fs::canonicalize(folder)?;
        if root.is_dir() {
            Ok(Self { root })
        } else {
            Err(io::ErrorKind::NotADirectory.into())
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn locate(&self, asked: &str) -> Result<Place, String> {
        let asked = asked.trim();
        if asked.is_empty() || asked == "." {
            return Ok(Place {
                path: self.root.clone(),
                inside: true,
            });
        }
        let path = self.full(asked)?;
        if !same_disk(&path, &plain(&self.root)) {
            return Ok(Place {
                path,
                inside: false,
            });
        }
        let path = real(&path).ok_or_else(|| format!("{asked} can't be found"))?;
        Ok(Place {
            inside: path.starts_with(&self.root),
            path,
        })
    }

    fn full(&self, asked: &str) -> Result<PathBuf, String> {
        let wrong = || format!("{asked} is not a path");
        let path = Path::new(asked);
        let named = path.components().filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy()),
            _ => None,
        });
        let strange =
            |name: &str| name.contains('\0') || (cfg!(target_os = "windows") && name.contains(':'));
        if named.into_iter().any(|name| strange(&name)) {
            return Err(wrong());
        }
        let on_a_disk = matches!(path.components().next(), Some(Component::Prefix(_)));
        if on_a_disk && !path.has_root() {
            return Err(wrong());
        }
        Ok(plain(&self.root).join(path))
    }

    pub fn show(&self, path: &Path) -> String {
        match path.strip_prefix(&self.root) {
            Ok(inside) if inside.as_os_str().is_empty() => ".".into(),
            Ok(inside) => slashes(inside),
            Err(_) => plain(path).display().to_string(),
        }
    }
}
