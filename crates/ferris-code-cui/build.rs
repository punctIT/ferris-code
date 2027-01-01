#[path = "../common/windows/resources.rs"]
mod resources;

fn main() {
    let about = "../common/windows/program.rc";
    let added = resources::add(about, "ferris-code-cui", "ferris-code in the terminal");
    added.manifest_optional().unwrap();
}
