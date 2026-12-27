use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::sync::OnceLock;

use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows_sys::Wdk::Storage::FileSystem::NtOpenDirectoryObject;
use windows_sys::Win32::Foundation::{
    HANDLE, OBJ_CASE_INSENSITIVE, RtlNtStatusToDosError, UNICODE_STRING,
};
use windows_sys::Win32::Storage::FileSystem::{READ_CONTROL, WRITE_DAC};
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;

use crate::project::commands::project_lock::windows::access::group::has_only_the_user;
use crate::project::commands::project_lock::windows::access::rights::{
    let_make_names, let_open_what_its_group_made,
};
use crate::project::commands::project_lock::windows::access::sid::Sid;
use crate::project::commands::project_lock::windows::done;

const LOOK_AND_MAKE: u32 = 0xF;

pub fn are_shared() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    *KNOWN.get_or_init(|| share().unwrap_or(false))
}

fn share() -> io::Result<bool> {
    if !has_only_the_user()? {
        return Ok(false);
    }
    let (all_commands, names) = (Sid::of_all_commands()?, names_of_the_session()?);
    let_make_names(&all_commands, names.as_raw_handle(), LOOK_AND_MAKE)?;
    let_open_what_its_group_made(names.as_raw_handle())?;
    Ok(true)
}

fn names_of_the_session() -> io::Result<OwnedHandle> {
    let mut session = 0;
    done(unsafe { ProcessIdToSessionId(std::process::id(), &raw mut session) })?;
    let path = format!("\\Sessions\\{session}\\BaseNamedObjects");
    let mut path: Vec<u16> = path.encode_utf16().collect();
    let length = size_of_val(&*path) as u16;
    let name = UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: path.as_mut_ptr(),
    };
    let wanted = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: ptr::null_mut(),
        ObjectName: &raw const name,
        Attributes: OBJ_CASE_INSENSITIVE,
        SecurityDescriptor: ptr::null(),
        SecurityQualityOfService: ptr::null(),
    };
    let mut names: HANDLE = ptr::null_mut();
    let rights = READ_CONTROL | WRITE_DAC;
    let result = unsafe { NtOpenDirectoryObject(&raw mut names, rights, &raw const wanted) };
    if result < 0 {
        let why = unsafe { RtlNtStatusToDosError(result) };
        return Err(io::Error::from_raw_os_error(why as i32));
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(names) })
}
