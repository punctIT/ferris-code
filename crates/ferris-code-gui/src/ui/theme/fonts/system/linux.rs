use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::{env, fs};

const DEEPEST: usize = 5;

pub const SANS: &[&str] = &[
    "OpenSans-Regular.ttf",
    "NotoSans-Regular.ttf",
    "Ubuntu-R.ttf",
    "LiberationSans-Regular.ttf",
    "DejaVuSans.ttf",
];
pub const SANS_MEDIUM: &[&str] = &[
    "OpenSans-Semibold.ttf",
    "OpenSans-SemiBold.ttf",
    "NotoSans-SemiBold.ttf",
    "Ubuntu-M.ttf",
    "LiberationSans-Bold.ttf",
    "DejaVuSans-Bold.ttf",
];
pub const MONO: &[&str] = &[
    "CascadiaMono-Regular.ttf",
    "CascadiaMono.ttf",
    "JetBrainsMono-Regular.ttf",
    "NotoSansMono-Regular.ttf",
    "UbuntuMono-R.ttf",
    "LiberationMono-Regular.ttf",
    "DejaVuSansMono.ttf",
];

pub fn find(name: &str) -> Option<PathBuf> {
    static INSTALLED: OnceLock<HashMap<String, PathBuf>> = OnceLock::new();
    let installed = INSTALLED.get_or_init(|| {
        let mut found = HashMap::new();
        for folder in folders() {
            look_in(&folder, DEEPEST, &mut found);
        }
        found
    });
    installed.get(name).cloned()
}

fn folders() -> Vec<PathBuf> {
    let of_the_user = env::home_dir().map(|home| home.join(".local/share/fonts"));
    let of_everyone = ["/usr/local/share/fonts", "/usr/share/fonts"].map(PathBuf::from);
    of_the_user.into_iter().chain(of_everyone).collect()
}

fn is_wanted(name: &str) -> bool {
    [SANS, SANS_MEDIUM, MONO].concat().contains(&name)
}

fn look_in(folder: &Path, deepest: usize, found: &mut HashMap<String, PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if deepest > 0 {
                look_in(&path, deepest - 1, found);
            }
        } else if let Some(name) = entry.file_name().to_str()
            && is_wanted(name)
        {
            found.entry(name.to_owned()).or_insert(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regular_font_has_its_heavier_sister() {
        let family = |name: &&str| {
            name.split('-')
                .next()
                .unwrap()
                .split('.')
                .next()
                .unwrap()
                .to_owned()
        };
        let heavier: Vec<_> = SANS_MEDIUM.iter().map(family).collect();
        assert!(SANS.iter().map(family).all(|name| heavier.contains(&name)));
    }
}
