use std::env;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use installer::package::{Contents, make};
use installer::product::Product;
use installer::product::payload;
use sha2::{Digest, Sha256};

const WITH_ITS_LIBRARIES: &str = "-C target-feature=+crt-static";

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
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = project.canonicalize().map_err(|e| e.to_string())?;
    let project = plain(&project);
    let to = project.join("target/installer");
    let work = to.join("work");
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let built = |package, program: &str| build(&project, &to.join("build"), package, program);

    let app = match ready_app()? {
        Some(app) => app,
        None => built("ferris-code-gui", "ferris-code-gui")?,
    };
    let empty_setup = built("installer", "ferris-code-setup")?;

    let product = Product::ferris_code();
    let package = to.join(product.package_file());
    let contents = Contents {
        app: &app,
        license: &project.join("LICENSE"),
        icon: &project.join("assets/icon/ferris-code.ico"),
    };
    make(&product, &contents, &work, &package)?;

    let setup = to.join(product.setup_file());
    fs::copy(&empty_setup, &setup).map_err(|e| format!("{}: {e}", setup.display()))?;
    payload::put(&package, &setup)?;
    fs::remove_dir_all(&work).map_err(|e| e.to_string())?;
    [package, setup].iter().try_for_each(|file| tell(file))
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

fn build(project: &Path, to: &Path, package: &str, program: &str) -> Result<PathBuf, String> {
    let cargo = env::var_os("CARGO").unwrap_or("cargo".into());
    let mut cargo = Command::new(cargo);
    cargo.args(["build", "--release", "--locked", "--package", package]);
    cargo.args(["--bin", program, "--target-dir"]).arg(to);
    cargo.current_dir(project);
    cargo.env("RUSTFLAGS", WITH_ITS_LIBRARIES);
    let ended = cargo.status().map_err(|e| format!("cargo: {e}"))?;
    if !ended.success() {
        return Err(format!("{program} was not built"));
    }
    Ok(to.join("release").join(program).with_extension("exe"))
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

fn plain(path: &Path) -> PathBuf {
    let start: Vec<u16> = r"\\?\".encode_utf16().collect();
    let units: Vec<u16> = path.as_os_str().encode_wide().collect();
    match units.strip_prefix(start.as_slice()) {
        Some(rest) => PathBuf::from(String::from_utf16_lossy(rest)),
        None => path.to_owned(),
    }
}
