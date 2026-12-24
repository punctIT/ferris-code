use std::ffi::c_void;
use std::path::Path;
use std::ptr::{from_ref, null, null_mut};
use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::Foundation::{
    ERROR_INSTALL_ALREADY_RUNNING, ERROR_INSTALL_PACKAGE_REJECTED, ERROR_INSTALL_USEREXIT,
    ERROR_SUCCESS, ERROR_SUCCESS_REBOOT_REQUIRED,
};
use windows_sys::Win32::System::ApplicationInstallationAndServicing::{
    INSTALLLOGMODE_ACTIONDATA, INSTALLLOGMODE_ACTIONSTART, INSTALLLOGMODE_ERROR,
    INSTALLLOGMODE_FATALEXIT, INSTALLLOGMODE_INFO, INSTALLLOGMODE_OUTOFDISKSPACE,
    INSTALLLOGMODE_VERBOSE, INSTALLLOGMODE_WARNING, INSTALLSTATE_ABSENT, INSTALLUILEVEL_NONE,
    MsiConfigureProductExW, MsiEnableLogW, MsiInstallProductW, MsiSetExternalUIW, MsiSetInternalUI,
};

use crate::product::wide_text::wide;

const NO_RESTART: &str = "REBOOT=ReallySuppress";
const LOG: &str = "ferris-code-setup.log";
const EVERYTHING: i32 = INSTALLLOGMODE_FATALEXIT
    | INSTALLLOGMODE_ERROR
    | INSTALLLOGMODE_WARNING
    | INSTALLLOGMODE_INFO
    | INSTALLLOGMODE_OUTOFDISKSPACE
    | INSTALLLOGMODE_ACTIONSTART
    | INSTALLLOGMODE_ACTIONDATA
    | INSTALLLOGMODE_VERBOSE;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub code: u32,
    pub why: String,
}

pub fn install(package: &Path) -> Result<(), Trouble> {
    let (package, how) = (wide(package), wide(NO_RESTART));
    ask(|| unsafe { MsiInstallProductW(package.as_ptr(), how.as_ptr()) })
}

pub fn uninstall(code: &str) -> Result<(), Trouble> {
    let (code, how) = (wide(code), wide(NO_RESTART));
    ask(|| unsafe { MsiConfigureProductExW(code.as_ptr(), 0, INSTALLSTATE_ABSENT, how.as_ptr()) })
}

fn ask(work: impl Fn() -> u32) -> Result<(), Trouble> {
    let said = Mutex::new(String::new());
    let filter = (INSTALLLOGMODE_ERROR | INSTALLLOGMODE_FATALEXIT) as u32;
    let context = from_ref(&said).cast::<c_void>();
    let log = wide(std::env::temp_dir().join(LOG));
    let code = unsafe {
        MsiSetInternalUI(INSTALLUILEVEL_NONE, null_mut());
        MsiEnableLogW(EVERYTHING as u32, log.as_ptr(), 0);
        MsiSetExternalUIW(Some(listen), filter, context);
        let code = work();
        MsiSetExternalUIW(None, 0, null());
        code
    };
    let said = said.into_inner().unwrap_or_else(PoisonError::into_inner);
    match code {
        ERROR_SUCCESS | ERROR_SUCCESS_REBOOT_REQUIRED => Ok(()),
        code => Err(Trouble {
            code,
            why: why(code, said),
        }),
    }
}

unsafe extern "system" fn listen(context: *mut c_void, _: u32, message: *const u16) -> i32 {
    if message.is_null() || context.is_null() {
        return 0;
    }
    let said = unsafe { &*context.cast::<Mutex<String>>() };
    let text = unsafe {
        let length = (0..).take_while(|at| *message.add(*at) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(message, length))
    };
    *said.lock().unwrap_or_else(PoisonError::into_inner) = text.trim().to_owned();
    0
}

fn why(code: u32, said: String) -> String {
    match code {
        ERROR_INSTALL_ALREADY_RUNNING => {
            "Windows is installing something else. Wait until it is done, then try again.".into()
        }
        ERROR_INSTALL_USEREXIT => "It was stopped before the end.".into(),
        ERROR_INSTALL_PACKAGE_REJECTED => {
            "The rules of this computer don't let you install programs.".into()
        }
        code if said.is_empty() => format!("Windows says only this: error {code}."),
        _ => said,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_package_is_a_trouble_with_a_reason() {
        let trouble = install(Path::new("C:\\not here\\at all.msi")).unwrap_err();
        assert_ne!(trouble.code, 0);
        assert!(!trouble.why.is_empty());
    }

    #[test]
    fn what_windows_said_is_kept() {
        assert_eq!(why(1603, "The disk is full.".into()), "The disk is full.");
        assert!(why(1603, String::new()).contains("1603"));
        assert!(why(1618, String::new()).starts_with("Windows is installing"));
    }
}
