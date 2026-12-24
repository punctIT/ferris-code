use std::io;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows_sys::Win32::Security::{CopySid, EqualSid, GetLengthSid, PSID};

use crate::project::commands::project_lock::windows::{done, wide};

pub const EVERYONE: &str = "S-1-1-0";
pub const SYSTEM: &str = "S-1-5-18";

pub struct Sid(Vec<u32>);

impl Sid {
    pub fn read(text: &str) -> io::Result<Self> {
        let text = wide(text);
        let mut found: PSID = ptr::null_mut();
        done(unsafe { ConvertStringSidToSidW(text.as_ptr(), &raw mut found) })?;
        let sid = unsafe { Self::copy(found) };
        unsafe { LocalFree(found) };
        sid
    }

    pub unsafe fn copy(from: PSID) -> io::Result<Self> {
        let length = unsafe { GetLengthSid(from) };
        let mut sid = vec![0u32; length.div_ceil(4) as usize];
        done(unsafe { CopySid(length, sid.as_mut_ptr().cast(), from) })?;
        Ok(Self(sid))
    }

    pub fn of_folder(folder: &Path) -> io::Result<Self> {
        let name = folder.to_string_lossy().to_lowercase();
        let [a, b, c, d] = fingerprint(&name);
        Self::read(&format!("S-1-5-21-{a}-{b}-{c}-{d}"))
    }

    pub fn raw(&self) -> PSID {
        self.0.as_ptr().cast_mut().cast()
    }

    pub unsafe fn is(&self, other: PSID) -> bool {
        unsafe { EqualSid(self.raw(), other) != 0 }
    }
}

pub fn fingerprint(text: &str) -> [u32; 4] {
    const START: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const STEP: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let bytes = "ferris-code\0".bytes().chain(text.bytes());
    let hash = bytes.fold(START, |hash, byte| {
        (hash ^ u128::from(byte)).wrapping_mul(STEP)
    });
    [96, 64, 32, 0].map(|shift| (hash >> shift) as u32)
}
