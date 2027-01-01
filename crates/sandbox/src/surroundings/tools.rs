use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::{env, fs};

type Found = (Vec<PathBuf>, Vec<(&'static str, PathBuf)>);

struct Tool {
    variable: Option<&'static str>,
    folder: &'static str,
    parts: &'static [&'static str],
}

const CARGO: &str = "CARGO_HOME";
const DOWNLOADED: &str = "registry";

const TOOLS: [Tool; 4] = [
    Tool {
        variable: Some(CARGO),
        folder: ".cargo",
        parts: &["bin", "config", "config.toml", "env", "git", DOWNLOADED],
    },
    Tool {
        variable: Some("RUSTUP_HOME"),
        folder: ".rustup",
        parts: &["settings.toml", "toolchains", "update-hashes"],
    },
    Tool {
        variable: Some("PYTHONUSERBASE"),
        folder: if cfg!(target_os = "windows") {
            "AppData/Roaming/Python"
        } else {
            ".local"
        },
        parts: if cfg!(target_os = "windows") {
            &[]
        } else {
            &["bin", "lib", "share/pipx", "share/uv"]
        },
    },
    Tool {
        variable: None,
        folder: ".config/git",
        parts: &["attributes", "config", "ignore"],
    },
];
const GIT_SETTINGS: &str = ".gitconfig";

const OF_PROGRAMS: [&str; 4] = ["bin", "sbin", "scripts", "shims"];
const HOLD_MORE_THAN_A_TOOL: [&str; 9] = [
    "",
    ".config",
    ".local",
    "AppData",
    "AppData/Local",
    "AppData/Roaming",
    "Desktop",
    "Documents",
    "Downloads",
];
const ONLY_NAMES_OF_APPS: &str = "WindowsApps";

pub fn found_in(home: &Path, root: &Path, own_home: &Path, path: &OsStr, online: bool) -> Found {
    let mut places = Vec::new();
    let mut variables = Vec::new();
    for tool in &TOOLS {
        let named = tool.variable.and_then(env::var_os).map(PathBuf::from);
        let named = named.filter(|named| named.is_absolute());
        let folder = named.unwrap_or_else(|| home.join(tool.folder));
        if !folder.is_dir() {
            continue;
        }
        let own = own_home.join(tool.folder);
        let has_its_own = tool.variable == Some(CARGO) && (online || own.join(DOWNLOADED).is_dir());
        if let Some(variable) = tool.variable {
            let used = if has_its_own { own } else { folder.clone() };
            variables.push((variable, used));
        }
        if tool.parts.is_empty() {
            places.push(folder);
        } else {
            places.extend(tool.parts.iter().map(|part| folder.join(part)));
        }
    }
    let settings = home.join(GIT_SETTINGS);
    if settings.is_file() {
        variables.push(("GIT_CONFIG_GLOBAL", settings.clone()));
        places.push(settings);
    }
    let programs = env::split_paths(path).filter(|folder| folder.starts_with(home));
    places.extend(programs.filter_map(|folder| tool_around(&folder, home)));
    places.retain(|place| is_where_it_says(place, home, root));
    places.sort();
    places.dedup_by(|place, above| place.starts_with(above));
    (places, variables)
}

fn tool_around(folder: &Path, home: &Path) -> Option<PathBuf> {
    let name = folder.file_name()?.to_string_lossy().to_lowercase();
    if name == ONLY_NAMES_OF_APPS.to_lowercase() || folder == home {
        return None;
    }
    let holds_more = |place: &Path| {
        let mut known = HOLD_MORE_THAN_A_TOOL.iter();
        known.any(|known| place == home.join(known))
    };
    let around = folder.parent().filter(|above| {
        OF_PROGRAMS.contains(&name.as_str()) && above.starts_with(home) && !holds_more(above)
    });
    let tool = around.unwrap_or(folder);
    (!holds_more(tool)).then(|| tool.to_owned())
}

fn is_where_it_says(place: &Path, home: &Path, root: &Path) -> bool {
    let Ok(real) = fs::canonicalize(place) else {
        return false;
    };
    let is_in = |folder: &Path| fs::canonicalize(folder).is_ok_and(|above| real.starts_with(above));
    if is_in(root) || place.components().any(|part| part == Component::ParentDir) {
        return false;
    }
    let inside = place.strip_prefix(home).ok();
    let first = inside.and_then(|inside| inside.components().next());
    first.is_none_or(|first| is_in(&home.join(first)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::link;
    use common::fake::TestFolder;

    #[test]
    fn a_tool_is_the_folder_around_its_programs() {
        let home = Path::new("/home/me");
        let around = |folder: &str| tool_around(&home.join(folder), home);
        let is = |folder: &str| Some(home.join(folder));
        assert_eq!(
            around(".nvm/versions/node/v24/bin"),
            is(".nvm/versions/node/v24")
        );
        assert_eq!(around(".pyenv/shims"), is(".pyenv"));
        assert_eq!(
            around("AppData/Local/Python/bin"),
            is("AppData/Local/Python")
        );
        assert_eq!(around("dev/app/target/debug"), is("dev/app/target/debug"));
        assert_eq!(around("bin"), is("bin"));
        assert_eq!(around(".local/bin"), is(".local/bin"));
        assert_eq!(around("AppData/Local/Microsoft/WindowsApps"), None);
        assert_eq!(around(""), None);
        assert_eq!(around("Desktop"), None);
    }

    #[test]
    fn keys_next_to_a_tool_stay_hidden() {
        let test = TestFolder::new("tools");
        for file in [
            "home/.cargo/bin/cargo",
            "home/.cargo/credentials.toml",
            "home/.config/git/credentials",
            "home/.config/git/ignore",
            "home/.gitconfig",
            "home/.git-credentials",
            "home/.ssh/id_rsa",
            "home/apps/node/bin/node",
        ] {
            test.write(file, "");
        }
        let home = test.path().join("home");
        let own = test.path().join("own");
        let path = env::join_paths([home.join("apps/node/bin")]).unwrap();
        let (places, _) = found_in(&home, &test.path().join("app"), &own, &path, false);
        let shown = |file: &str| {
            let file = home.join(file);
            places.iter().any(|place| file.starts_with(place))
        };
        assert!(shown(".gitconfig") && shown(".config/git/ignore") && shown("apps/node/bin/node"));
        assert!(!shown(".cargo/credentials.toml") && !shown(".config/git/credentials"));
        assert!(!shown(".git-credentials") && !shown(".ssh/id_rsa"));
    }

    #[test]
    fn a_project_does_not_pass_for_a_tool() {
        let test = TestFolder::new("tools-project");
        for file in ["home/app/out/a", "home/other/out/a", "home/.ssh/id_rsa"] {
            test.write(file, "");
        }
        let home = test.path().join("home");
        let (app, other) = (home.join("app"), home.join("other/out"));
        let path = env::join_paths([&app.join("out"), &other]).unwrap();
        let tools = || {
            let own = test.path().join("own");
            let (places, _) = found_in(&home, &app, &own, &path, false);
            let mut places = places.into_iter();
            places.find(|place| place.starts_with(home.join("app")) || place.starts_with(&other))
        };
        assert_eq!(tools(), Some(other.clone()));
        fs::remove_dir_all(&other).unwrap();
        link(&other, &home.join(".ssh"));
        assert_eq!(tools(), None);
    }
}
