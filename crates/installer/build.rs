#[path = "../common/windows/resources.rs"]
mod resources;

fn main() {
    println!("cargo:rerun-if-changed=windows/setup.manifest");
    let added = resources::add("windows/setup.rc", "ferris-code-setup", "ferris-code setup");
    added.manifest_required().unwrap();
}
