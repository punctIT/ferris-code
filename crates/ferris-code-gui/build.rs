#[path = "../common/windows/resources.rs"]
mod resources;

fn main() {
    let about = "../common/windows/program.rc";
    let added = resources::add(about, "ferris-code-gui", "ferris-code");
    added.manifest_optional().unwrap();
}
