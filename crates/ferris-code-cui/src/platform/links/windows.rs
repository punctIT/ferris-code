use std::ptr;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const LARGEST_ERROR: isize = 32;

pub fn open(link: &str) -> bool {
    let link: Vec<u16> = link.encode_utf16().chain([0]).collect();
    let opened = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            ptr::null(),
            link.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    opened as isize > LARGEST_ERROR
}
