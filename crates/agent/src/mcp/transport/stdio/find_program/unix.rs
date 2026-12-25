use std::fs::Metadata;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const MAY_RUN: u32 = 0o111;

pub fn with_ending(path: &Path) -> Option<PathBuf> {
    let file = path.metadata().ok().filter(Metadata::is_file)?;
    (file.permissions().mode() & MAY_RUN != 0).then(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use crate::fake::TestFolder;
    use crate::mcp::transport::stdio::find_program::{find, in_folders};

    #[test]
    fn a_program_is_a_file_that_may_run() {
        let test = TestFolder::new("mcp-find");
        for name in ["one/npx", "two/npx", "app/run"] {
            test.write(name, "");
        }
        let inside = |name: &str| test.path().join(name);
        for name in ["two/npx", "app/run"] {
            fs::set_permissions(inside(name), Permissions::from_mode(0o755)).unwrap();
        }
        let folders = std::env::join_paths([inside("one"), inside("two")]).unwrap();
        let npx = |name: &str| in_folders(Path::new(name), &folders);
        assert_eq!(npx("npx"), Some(inside("two/npx")));
        assert_eq!(npx("node"), None);
        let app = inside("app");
        assert_eq!(find("./run", Some(&app)), Some(app.join("./run")));
        assert!(find("../one/npx", Some(&app)).is_none());
        assert!(find("..", Some(&app)).is_none());
    }
}
