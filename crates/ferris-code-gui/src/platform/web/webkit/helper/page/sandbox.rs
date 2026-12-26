use std::path::Path;
use std::process::{Command, Stdio};

const WALLS: &str = "/usr/bin/bwrap";
const DOORMAN: &str = "/usr/bin/xdg-dbus-proxy";

pub fn works() -> bool {
    if !Path::new(WALLS).exists() || !Path::new(DOORMAN).exists() {
        return false;
    }
    let tried = Command::new(WALLS)
        .args(["--unshare-all", "--ro-bind", "/", "/", "--proc", "/proc"])
        .args(["--dev", "/dev", "true"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    tried.is_ok_and(|status| status.success())
}
