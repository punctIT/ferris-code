use embed_resource::CompilationResult;

const ICON: &str = "../../assets/icon/ferris-code.ico";

pub fn add(file: &str, program: &str, title: &str) -> CompilationResult {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return CompilationResult::NotWindows;
    }
    println!("cargo:rerun-if-changed={file}");
    println!("cargo:rerun-if-changed={ICON}");
    let of_the_package = |name: &str| std::env::var(format!("CARGO_PKG_{name}")).unwrap();
    let mut names = ["MAJOR", "MINOR", "PATCH"]
        .map(|part| format!("{part}={}", of_the_package(&format!("VERSION_{part}"))))
        .to_vec();
    names.extend([
        format!("VERSION=\"{}\"", of_the_package("VERSION")),
        format!("PROGRAM=\"{program}.exe\""),
        format!("TITLE=\"{title}\""),
    ]);
    embed_resource::compile_for(file, [program], names)
}
