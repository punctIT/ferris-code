use std::path::Path;
use std::{env, fs};

pub fn started_in() -> Option<String> {
    let folder = env::current_dir().ok()?;
    let program = env::current_exe().ok()?;
    let is_own = program.parent() == Some(&folder);
    let is_home = env::home_dir().is_some_and(|home| is_same(&home, &folder));
    let is_root = folder.parent().is_none();
    let is_a_project = !is_own && !is_home && !is_root && !is_of_the_system(&folder);
    is_a_project.then(|| folder.display().to_string())
}

fn is_same(one: &Path, other: &Path) -> bool {
    let whole = |path: &Path| fs::canonicalize(path).ok();
    whole(one).is_some_and(|one| whole(other) == Some(one))
}

fn is_of_the_system(folder: &Path) -> bool {
    let root = env::var_os("SystemRoot");
    root.is_some_and(|root| folder.starts_with(root))
}
