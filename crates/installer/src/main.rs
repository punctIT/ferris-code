use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use installer::{Job, Product, build, built, make};
use sha2::{Digest, Sha256};

const APP: &str = "ferris-code-gui";
const TERMINAL_APP: &str = "ferris-code-cui";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2);
    let project = project.ok_or("the project has no folder")?;
    let to = project.join("target/installer");
    fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let ready = Ready::asked(env::args_os().skip(1))?;
    let missing: Vec<&str> = [(APP, &ready.app), (TERMINAL_APP, &ready.terminal)]
        .into_iter()
        .filter_map(|(name, ready)| ready.is_none().then_some(name))
        .collect();
    build(project, &to, &missing)?;
    let made = make(&Job {
        product: Product::ferris_code(),
        project,
        app: &ready.app.unwrap_or_else(|| built(&to, APP)),
        terminal: &ready.terminal.unwrap_or_else(|| built(&to, TERMINAL_APP)),
        to: &to,
    })?;
    made.iter().try_for_each(|file| tell(file))
}

#[derive(Debug, Default, PartialEq)]
struct Ready {
    app: Option<PathBuf>,
    terminal: Option<PathBuf>,
}

impl Ready {
    fn asked(mut words: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let mut ready = Self::default();
        while let Some(word) = words.next() {
            let place = match word.to_str() {
                Some("--app") => &mut ready.app,
                Some("--terminal-app") => &mut ready.terminal,
                _ => return Err(format!("what is {}?", word.display())),
            };
            let program = words.next().map(PathBuf::from);
            let program = program.filter(|program| program.is_file());
            *place = Some(program.ok_or(format!("{} needs a program", word.display()))?);
        }
        Ok(ready)
    }
}

fn tell(file: &Path) -> Result<(), String> {
    let bytes = fs::read(file).map_err(|e| e.to_string())?;
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let size = bytes.len() as f64 / 1_000_000.0;
    println!("{}\n  {size:.1} MB, SHA-256 {hash}", file.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_that_are_ready_are_not_built_again() {
        let asked = |words: &[&str]| Ready::asked(words.iter().map(OsString::from));
        assert_eq!(asked(&[]), Ok(Ready::default()));
        let this = env::current_exe().unwrap();
        let signed = this.to_str().unwrap();
        let ready = asked(&["--terminal-app", signed]).unwrap();
        assert_eq!((ready.app, ready.terminal), (None, Some(this.clone())));
        assert!(asked(&["--app"]).is_err());
        assert!(asked(&["--app", "nowhere"]).is_err());
        assert!(asked(&[signed]).is_err());
    }
}
