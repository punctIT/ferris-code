const RESOURCES: &str = "windows/setup.rc";
const MANIFEST: &str = "windows/setup.manifest";
const ICON: &str = "../../assets/icon/ferris-code.ico";
const SETUP: &str = "ferris-code-setup";

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    for file in [RESOURCES, MANIFEST, ICON] {
        println!("cargo:rerun-if-changed={file}");
    }
    let part = |name: &str| std::env::var(format!("CARGO_PKG_VERSION_{name}")).unwrap();
    let mut names = ["MAJOR", "MINOR", "PATCH"]
        .map(|name| format!("{name}={}", part(name)))
        .to_vec();
    names.push(format!(
        "VERSION=\"{}\"",
        std::env::var("CARGO_PKG_VERSION").unwrap()
    ));
    embed_resource::compile_for(RESOURCES, [SETUP], names)
        .manifest_required()
        .unwrap();
}
