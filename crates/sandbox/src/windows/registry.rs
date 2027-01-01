use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::Storage::FileSystem::WRITE_DAC;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, RegCloseKey, RegOpenKeyExW,
};

use crate::windows::access::rights::keep_out_of_key;
use crate::windows::access::sid::Sid;
use crate::windows::wide;

const HOLD_SECRETS: [&str; 6] = [
    "Software\\Martin Prikryl",
    "Software\\OpenSSH",
    "Software\\ORL",
    "Software\\RealVNC",
    "Software\\SimonTatham",
    "Software\\TightVNC",
];

pub fn hide_secrets(from: &Sid) {
    for name in HOLD_SECRETS {
        let _ = hide(from, name);
    }
}

fn hide(from: &Sid, name: &str) -> io::Result<()> {
    let name = wide(name);
    let rights = KEY_READ | WRITE_DAC;
    let mut key: HKEY = ptr::null_mut();
    let opened =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, name.as_ptr(), 0, rights, &raw mut key) };
    match opened {
        ERROR_SUCCESS => {
            let hidden = keep_out_of_key(from, key);
            unsafe { RegCloseKey(key) };
            hidden
        }
        ERROR_FILE_NOT_FOUND => Ok(()),
        other => Err(io::Error::from_raw_os_error(other as i32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    use common::fake::TestFolder;

    use crate::set_apart;
    use crate::tests::run;

    struct Key(String);

    fn registry(words: &[&str]) -> (bool, String) {
        let mut asking = Command::new("reg");
        asking.args(words).stdin(Stdio::null());
        set_apart(&mut asking);
        let told = asking.output().unwrap();
        let output = String::from_utf8_lossy(&told.stdout).into_owned();
        (told.status.success(), output)
    }

    impl Key {
        fn new() -> Self {
            let id = std::process::id();
            let key = Self(format!("Software\\ferris-code-test-{id}"));
            let deep = format!("{}\\deep", key.full());
            for (at, name) in [(&*key.full(), "word"), (&*deep, "deeper")] {
                assert!(registry(&["add", at, "/v", name, "/d", "safe", "/f"]).0);
            }
            key
        }

        fn full(&self) -> String {
            format!("HKCU\\{}", self.0)
        }
    }

    impl Drop for Key {
        fn drop(&mut self) {
            registry(&["delete", &self.full(), "/f"]);
        }
    }

    #[test]
    fn what_the_registry_hides_stays_open_for_the_user() {
        let test = TestFolder::new("room-registry");
        let key = Key::new();
        let ask = format!("reg query {} /s; exit $LASTEXITCODE", key.full());
        let (code, output) = run(&ask, test.path());
        assert!(code == 0 && output.contains("safe"), "{output}");
        let all_commands = Sid::of_all_commands().unwrap();
        for _ in 0..2 {
            hide(&all_commands, &key.0).unwrap();
        }
        hide(&all_commands, "Software\\ferris-code-is-not-there").unwrap();
        for deeper in ["", "\\deep"] {
            let ask = format!("reg query {}{deeper}; exit $LASTEXITCODE", key.full());
            let (code, output) = run(&ask, test.path());
            assert!(code != 0 && !output.contains("safe"), "{output}");
        }
        let (is_open, output) = registry(&["query", &key.full(), "/s"]);
        assert!(is_open && output.matches("safe").count() == 2, "{output}");
        assert!(registry(&["add", &key.full(), "/v", "new", "/d", "x", "/f"]).0);
    }
}
