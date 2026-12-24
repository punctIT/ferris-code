use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Security::{
    CreateRestrictedToken, DISABLE_MAX_PRIVILEGE, GetTokenInformation, LUA_TOKEN,
    SID_AND_ATTRIBUTES, SetTokenInformation, TOKEN_ADJUST_DEFAULT, TOKEN_ASSIGN_PRIMARY,
    TOKEN_DEFAULT_DACL, TOKEN_DUPLICATE, TOKEN_GROUPS, TOKEN_INFORMATION_CLASS, TOKEN_QUERY,
    TOKEN_USER, TokenDefaultDacl, TokenLogonSid, TokenUser, WRITE_RESTRICTED,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::project::commands::project_lock::windows::done;
use crate::project::commands::project_lock::windows::rights::List;
use crate::project::commands::project_lock::windows::sid::{EVERYONE, SYSTEM, Sid};

pub fn locked_to(owner: &Sid) -> io::Result<OwnedHandle> {
    let own = own_token()?;
    let logon = groups_logon(&own)?;
    let everyone = Sid::read(EVERYONE)?;
    let only = [owner, &logon, &everyone].map(|sid| SID_AND_ATTRIBUTES {
        Sid: sid.raw(),
        Attributes: 0,
    });
    let mut new: HANDLE = ptr::null_mut();
    done(unsafe {
        CreateRestrictedToken(
            own.as_raw_handle(),
            DISABLE_MAX_PRIVILEGE | LUA_TOKEN | WRITE_RESTRICTED,
            0,
            ptr::null(),
            0,
            ptr::null(),
            only.len() as u32,
            only.as_ptr(),
            &raw mut new,
        )
    })?;
    let new = unsafe { OwnedHandle::from_raw_handle(new) };
    let list = List::everything_for(&[&user(&own)?, &Sid::read(SYSTEM)?, owner])?;
    let usual = TOKEN_DEFAULT_DACL {
        DefaultDacl: list.raw(),
    };
    set(&new, TokenDefaultDacl, &usual)?;
    Ok(new)
}

fn set<T>(token: &OwnedHandle, what: TOKEN_INFORMATION_CLASS, to: &T) -> io::Result<()> {
    let (value, size) = ((&raw const *to).cast(), size_of::<T>() as u32);
    done(unsafe { SetTokenInformation(token.as_raw_handle(), what, value, size) })
}

fn own_token() -> io::Result<OwnedHandle> {
    let rights = TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT;
    let mut token: HANDLE = ptr::null_mut();
    done(unsafe { OpenProcessToken(GetCurrentProcess(), rights, &raw mut token) })?;
    Ok(unsafe { OwnedHandle::from_raw_handle(token) })
}

fn about(token: &OwnedHandle, what: TOKEN_INFORMATION_CLASS) -> io::Result<Vec<u64>> {
    let token = token.as_raw_handle();
    let mut size = 0;
    unsafe { GetTokenInformation(token, what, ptr::null_mut(), 0, &raw mut size) };
    let mut buffer = vec![0u64; size.div_ceil(8) as usize];
    let room: *mut c_void = buffer.as_mut_ptr().cast();
    done(unsafe { GetTokenInformation(token, what, room, size, &raw mut size) })?;
    Ok(buffer)
}

fn user(token: &OwnedHandle) -> io::Result<Sid> {
    let buffer = about(token, TokenUser)?;
    let user = buffer.as_ptr().cast::<TOKEN_USER>();
    unsafe { Sid::copy((*user).User.Sid) }
}

fn groups_logon(token: &OwnedHandle) -> io::Result<Sid> {
    let buffer = about(token, TokenLogonSid)?;
    let groups = buffer.as_ptr().cast::<TOKEN_GROUPS>();
    if buffer.is_empty() || unsafe { (*groups).GroupCount } == 0 {
        return Err(io::ErrorKind::NotFound.into());
    }
    unsafe { Sid::copy((*groups).Groups[0].Sid) }
}
