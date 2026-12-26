use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use installer::{Job, Product, build, make};
use sha2::{Digest, Sha256};

const APP: &str = "ferris-code-gui";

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
    let app = match ready_app()? {
        Some(app) => app,
        None => build(project, &to, APP)?,
    };
    let made = make(&Job {
        product: Product::ferris_code(),
        project,
        app: &app,
        to: &to,
    })?;
    made.iter().try_for_each(|file| tell(file))
}

fn ready_app() -> Result<Option<PathBuf>, String> {
    let mut asked = env::args_os().skip(1);
    match asked.next() {
        None => Ok(None),
        Some(word) if word == "--app" => {
            let app = asked.next().map(PathBuf::from);
            let app = app.filter(|app| app.is_file());
            app.map(Some).ok_or("--app needs a program".into())
        }
        Some(word) => Err(format!("what is {}?", word.display())),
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
