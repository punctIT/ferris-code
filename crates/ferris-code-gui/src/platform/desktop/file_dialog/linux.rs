use std::{env, thread};

use zbus::blocking::Connection;

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PLACE: &str = "/org/freedesktop/portal/desktop";
const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const WITHOUT_A_PORTAL: &str = "zenity";

pub fn can_open() -> bool {
    has_a_portal() || is_a_program(WITHOUT_A_PORTAL)
}

pub fn start(ask: impl FnOnce() + Send + 'static) {
    thread::spawn(ask);
}

fn has_a_portal() -> bool {
    let Ok(bus) = Connection::session() else {
        return false;
    };
    let version = (CHOOSER, "version");
    bus.call_method(Some(PORTAL), PLACE, Some(PROPERTIES), "Get", &version)
        .is_ok()
}

fn is_a_program(name: &str) -> bool {
    let folders = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&folders).any(|folder| folder.join(name).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_are_looked_for_by_name() {
        assert!(is_a_program("sh"));
        assert!(!is_a_program("ferris-code-has-no-such-program"));
    }
}
