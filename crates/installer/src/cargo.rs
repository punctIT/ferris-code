use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::system;

const FOLDER: &str = "build";
const FLAGS: &str = "CARGO_ENCODED_RUSTFLAGS";
const BETWEEN_FLAGS: &str = "\u{1f}";
const FOR_OTHERS: &str = "FERRIS_CODE_FOR_OTHERS";

fn named(folder: &Path, name: &str) -> OsString {
    let mut flag = OsString::from("--remap-path-prefix=");
    flag.push(folder);
    flag.push("=");
    flag.push(name);
    flag
}

fn flags(project: &Path, home: Option<&Path>, crates: Option<PathBuf>) -> OsString {
    let crates = crates.or_else(|| home.map(|home| home.join(".cargo")));
    let mut flags: Vec<OsString> = system::COMPILER_FLAGS.iter().map(Into::into).collect();
    flags.extend(home.map(|home| named(home, "home")));
    flags.extend(crates.map(|crates| named(&crates, "cargo")));
    flags.push(named(project, "ferris-code"));
    flags.join(BETWEEN_FLAGS.as_ref())
}

pub fn built(to: &Path, program: &str) -> PathBuf {
    let built = to.join(FOLDER).join("release").join(program);
    built.with_extension(env::consts::EXE_EXTENSION)
}

pub fn build(project: &Path, to: &Path, programs: &[&str]) -> Result<(), String> {
    if programs.is_empty() {
        return Ok(());
    }
    let cargo = env::var_os("CARGO").unwrap_or("cargo".into());
    let mut cargo = Command::new(cargo);
    cargo.args(["build", "--release", "--locked", "--workspace"]);
    cargo.arg("--target-dir").arg(to.join(FOLDER));
    for program in programs {
        cargo.args(["--bin", program]);
    }
    cargo.current_dir(project);
    let crates = env::var_os("CARGO_HOME").map(PathBuf::from);
    cargo.env(FLAGS, flags(project, env::home_dir().as_deref(), crates));
    cargo.env(FOR_OTHERS, "1");
    let ended = cargo.status().map_err(|e| format!("cargo: {e}"))?;
    if !ended.success() {
        return Err(format!("{} was not built", programs.join(" or ")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_of_the_builder_stay_out_of_the_program() {
        let (home, project) = (
            Path::new("/home/someone"),
            Path::new("/home/someone/my code"),
        );
        let flags = flags(project, Some(home), None).into_string().unwrap();
        let mut last: Vec<&str> = flags.rsplit(BETWEEN_FLAGS).take(3).collect();
        last.reverse();
        assert_eq!(last[0], "--remap-path-prefix=/home/someone=home");
        assert!(last[1].ends_with(".cargo=cargo"), "{}", last[1]);
        assert_eq!(
            last[2],
            "--remap-path-prefix=/home/someone/my code=ferris-code"
        );
    }
}
