use std::fs::{self, DirBuilder, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;

const ONLY_THE_USER: u32 = 0o700;

pub fn keep_private(folder: &Path) -> io::Result<()> {
    let mut maker = DirBuilder::new();
    maker.recursive(true).mode(ONLY_THE_USER).create(folder)?;
    fs::set_permissions(folder, Permissions::from_mode(ONLY_THE_USER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_else_can_look_in() {
        let base = std::env::temp_dir().join(format!("ferris-code-private-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (new, old) = (base.join("new/ferris-code"), base.join("ferris-code"));
        fs::create_dir_all(&old).unwrap();
        fs::set_permissions(&old, Permissions::from_mode(0o755)).unwrap();
        for folder in [&new, &old] {
            keep_private(folder).unwrap();
            let mode = fs::metadata(folder).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, ONLY_THE_USER);
        }
        fs::remove_dir_all(&base).unwrap();
    }
}
