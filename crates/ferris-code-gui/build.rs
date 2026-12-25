const RESOURCES: &str = "windows/app.rc";
const ICON: &str = "../../assets/icon/ferris-code.ico";

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed={RESOURCES}");
    println!("cargo:rerun-if-changed={ICON}");
    let part = |name: &str| std::env::var(format!("CARGO_PKG_VERSION_{name}")).unwrap();
    let mut names = ["MAJOR", "MINOR", "PATCH"]
        .map(|name| format!("{name}={}", part(name)))
        .to_vec();
    names.push(format!(
        "VERSION=\"{}\"",
        std::env::var("CARGO_PKG_VERSION").unwrap()
    ));
    embed_resource::compile(RESOURCES, names)
        .manifest_optional()
        .unwrap();
}
