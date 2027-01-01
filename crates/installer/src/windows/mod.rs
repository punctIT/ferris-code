pub mod package;
#[allow(unsafe_code)]
pub mod payload;
pub mod setup;
mod wide_text;

use std::fs;
use std::path::PathBuf;

use crate::windows::package::Contents;
use crate::{Job, Product, build, built};

pub const EXE: &str = "ferris-code.exe";
pub const TERMINAL_EXE: &str = "ferris-code-cui.exe";
pub const COMPILER_FLAGS: &[&str] = &["-Ctarget-feature=+crt-static"];
const SETUP: &str = "ferris-code-setup";

fn package_file(product: &Product) -> String {
    format!("{}-{}-x64.msi", product.name, product.version)
}

fn setup_file(product: &Product) -> String {
    format!("{}-{}-setup.exe", product.name, product.version)
}

pub fn make(job: &Job<'_>) -> Result<Vec<PathBuf>, String> {
    let work = job.to.join("work");
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    build(job.project, job.to, &[SETUP])?;
    let package = job.to.join(package_file(&job.product));
    let contents = Contents {
        app: job.app,
        terminal: job.terminal,
        license: &job.project.join("LICENSE"),
        icon: &job.project.join("assets/icon/ferris-code.ico"),
    };
    package::make(&job.product, &contents, &work, &package)?;

    let setup = job.to.join(setup_file(&job.product));
    fs::copy(built(job.to, SETUP), &setup).map_err(|e| format!("{}: {e}", setup.display()))?;
    payload::put(&package, &setup)?;
    fs::remove_dir_all(&work).map_err(|e| e.to_string())?;
    Ok(vec![package, setup])
}
