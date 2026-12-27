use std::io;
use std::ptr;
use std::slice;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::NetworkManagement::NetManagement::{
    NET_DISPLAY_USER, NetApiBufferFree, NetQueryDisplayInformation, UF_ACCOUNTDISABLE,
};
use windows_sys::Win32::Security::{LookupAccountSidW, SID_NAME_USE};
use windows_sys::Win32::System::WindowsProgramming::GetComputerNameW;

use crate::project::commands::project_lock::windows::access::sid::Sid;
use crate::project::commands::project_lock::windows::access::token::own_user_and_group;
use crate::project::commands::project_lock::windows::done;

const EVERY_ACCOUNT: u32 = 513;
const USERS: u32 = 1;
const LONGEST: usize = 256;

pub fn has_only_the_user() -> io::Result<bool> {
    let (user, group) = own_user_and_group()?;
    if group == user {
        return Ok(true);
    }
    let is_every_account = group == user.beside(EVERY_ACCOUNT);
    Ok(is_every_account && is_of_this_computer(&user)? && is_the_only_account(&user)?)
}

fn is_of_this_computer(user: &Sid) -> io::Result<bool> {
    let (mut name, mut place) = ([0u16; LONGEST], [0u16; LONGEST]);
    let (mut name_size, mut place_size) = (LONGEST as u32, LONGEST as u32);
    let mut kind: SID_NAME_USE = 0;
    done(unsafe {
        LookupAccountSidW(
            ptr::null(),
            user.raw(),
            name.as_mut_ptr(),
            &raw mut name_size,
            place.as_mut_ptr(),
            &raw mut place_size,
            &raw mut kind,
        )
    })?;
    let (mut computer, mut size) = ([0u16; LONGEST], LONGEST as u32);
    done(unsafe { GetComputerNameW(computer.as_mut_ptr(), &raw mut size) })?;
    Ok(place[..place_size as usize] == computer[..size as usize])
}

fn is_the_only_account(user: &Sid) -> io::Result<bool> {
    let (mut count, mut found) = (0, ptr::null_mut());
    let (all, none) = (u32::MAX, ptr::null());
    let result = unsafe {
        NetQueryDisplayInformation(none, USERS, 0, 100, all, &raw mut count, &raw mut found)
    };
    if result != ERROR_SUCCESS || count == 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }
    let accounts =
        unsafe { slice::from_raw_parts(found.cast::<NET_DISPLAY_USER>(), count as usize) };
    let in_use = accounts
        .iter()
        .filter(|one| one.usri1_flags & UF_ACCOUNTDISABLE == 0);
    let is_alone = in_use.map(|one| one.usri1_user_id).eq([user.number()]);
    unsafe { NetApiBufferFree(found) };
    Ok(is_alone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_accounts_of_this_computer_can_be_read() {
        let (user, _) = own_user_and_group().unwrap();
        assert!(is_of_this_computer(&user).is_ok());
        assert!(is_the_only_account(&user).is_ok());
        assert!(!is_the_only_account(&user.beside(EVERY_ACCOUNT)).unwrap());
        assert!(has_only_the_user().is_ok());
    }
}
