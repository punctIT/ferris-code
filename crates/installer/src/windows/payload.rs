use std::fs;
use std::path::Path;
use std::ptr::null;
use std::slice;
use std::thread::sleep;
use std::time::Duration;

use windows_sys::Win32::System::LibraryLoader::{
    BeginUpdateResourceW, EndUpdateResourceW, FindResourceW, LoadResource, LockResource,
    SizeofResource, UpdateResourceW,
};

use crate::windows::wide_text::wide;

const PLAIN_DATA: *const u16 = 10 as _;
const PLACE: *const u16 = 1 as _;
const TRIES: usize = 10;

pub fn put(package: &Path, setup: &Path) -> Result<(), String> {
    let bytes = fs::read(package).map_err(|e| format!("{}: {e}", package.display()))?;
    let mut last = Ok(());
    for _ in 0..TRIES {
        last = write(&bytes, setup);
        if last.is_ok() {
            break;
        }
        sleep(Duration::from_millis(500));
    }
    last.map_err(|e| format!("{}: {e}", setup.display()))
}

fn write(bytes: &[u8], setup: &Path) -> Result<(), std::io::Error> {
    let size = u32::try_from(bytes.len()).map_err(std::io::Error::other)?;
    let last = std::io::Error::last_os_error;
    unsafe {
        let update = BeginUpdateResourceW(wide(setup).as_ptr(), 0);
        if update.is_null() {
            return Err(last());
        }
        let data = bytes.as_ptr().cast();
        let is_in = UpdateResourceW(update, PLAIN_DATA, PLACE, 0, data, size) != 0;
        let why = last();
        if EndUpdateResourceW(update, i32::from(!is_in)) == 0 {
            return Err(last());
        }
        if is_in { Ok(()) } else { Err(why) }
    }
}

pub fn take() -> Option<&'static [u8]> {
    unsafe {
        let this = null::<u8>() as _;
        let place = FindResourceW(this, PLACE, PLAIN_DATA);
        if place.is_null() {
            return None;
        }
        let bytes = LockResource(LoadResource(this, place));
        let size = SizeofResource(this, place) as usize;
        (!bytes.is_null()).then(|| slice::from_raw_parts(bytes.cast(), size))
    }
}
