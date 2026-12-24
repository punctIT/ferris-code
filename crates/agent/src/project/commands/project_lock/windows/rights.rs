use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, GENERIC_ALL, LocalFree, WIN32_ERROR};
use windows_sys::Win32::Security::Authorization::{
    ACCESS_MODE, DENY_ACCESS, EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW,
    NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, SetEntriesInAclW, SetNamedSecurityInfoW, TRUSTEE_IS_SID,
    TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, GetAce, NO_INHERITANCE,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_DELETE_CHILD, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    READ_CONTROL, SYNCHRONIZE, WRITE_DAC, WRITE_OWNER,
};
use windows_sys::Win32::System::SystemServices::{ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE};

use crate::project::commands::project_lock::windows::sid::Sid;
use crate::project::commands::project_lock::windows::wide;

const WORK: u32 = FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;
const CHANGE: u32 = (FILE_GENERIC_WRITE & !(READ_CONTROL | SYNCHRONIZE))
    | DELETE
    | FILE_DELETE_CHILD
    | WRITE_DAC
    | WRITE_OWNER;

struct Freed(*mut c_void);

impl Drop for Freed {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

pub struct List(Freed);

impl List {
    fn with(old: *const ACL, entries: &[EXPLICIT_ACCESS_W]) -> io::Result<Self> {
        let mut new: *mut ACL = ptr::null_mut();
        let count = entries.len() as u32;
        worked(unsafe { SetEntriesInAclW(count, entries.as_ptr(), old, &raw mut new) })?;
        Ok(Self(Freed(new.cast())))
    }

    pub fn everything_for(who: &[&Sid]) -> io::Result<Self> {
        let entry = |who: &&Sid| entry(who, GENERIC_ALL, GRANT_ACCESS, NO_INHERITANCE);
        let entries: Vec<_> = who.iter().map(entry).collect();
        Self::with(ptr::null(), &entries)
    }

    pub fn raw(&self) -> *mut ACL {
        self.0.0.cast()
    }
}

fn entry(who: &Sid, rights: u32, mode: ACCESS_MODE, inheritance: u32) -> EXPLICIT_ACCESS_W {
    EXPLICIT_ACCESS_W {
        grfAccessPermissions: rights,
        grfAccessMode: mode,
        grfInheritance: inheritance,
        Trustee: TRUSTEE_W {
            pMultipleTrustee: ptr::null_mut(),
            MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_UNKNOWN,
            ptstrName: who.raw().cast(),
        },
    }
}

fn worked(result: WIN32_ERROR) -> io::Result<()> {
    if result == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

pub fn let_work(who: &Sid, folder: &Path) -> io::Result<()> {
    add(who, folder, WORK, GRANT_ACCESS)
}

pub fn lets_work(who: &Sid, folder: &Path) -> io::Result<bool> {
    let now = Rights::of(folder)?;
    Ok(now.have(who, WORK, GRANT_ACCESS))
}

pub fn keep_from_changing(who: &Sid, place: &Path) -> io::Result<()> {
    add(who, place, CHANGE, DENY_ACCESS)
}

struct Rights {
    name: Vec<u16>,
    list: *mut ACL,
    _whole: Freed,
}

impl Rights {
    fn of(place: &Path) -> io::Result<Self> {
        let name = wide(place);
        let mut list: *mut ACL = ptr::null_mut();
        let mut whole = ptr::null_mut();
        worked(unsafe {
            GetNamedSecurityInfoW(
                name.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                ptr::null_mut(),
                ptr::null_mut(),
                &raw mut list,
                ptr::null_mut(),
                &raw mut whole,
            )
        })?;
        let _whole = Freed(whole);
        if list.is_null() {
            return Err(io::Error::other("its disk keeps no rights for files"));
        }
        Ok(Self { name, list, _whole })
    }

    fn have(&self, who: &Sid, rights: u32, mode: ACCESS_MODE) -> bool {
        let wanted = if mode == DENY_ACCESS {
            ACCESS_DENIED_ACE_TYPE
        } else {
            ACCESS_ALLOWED_ACE_TYPE
        };
        let count = u32::from(unsafe { (*self.list).AceCount });
        (0..count).any(|place| {
            let mut found = ptr::null_mut();
            if unsafe { GetAce(self.list, place, &raw mut found) } == 0 {
                return false;
            }
            let found = found.cast::<ACCESS_ALLOWED_ACE>();
            unsafe {
                u32::from((*found).Header.AceType) == wanted
                    && (*found).Mask & rights == rights
                    && who.is((&raw mut (*found).SidStart).cast())
            }
        })
    }
}

fn add(who: &Sid, place: &Path, rights: u32, mode: ACCESS_MODE) -> io::Result<()> {
    let now = Rights::of(place)?;
    if now.have(who, rights, mode) {
        return Ok(());
    }
    let inheritance = SUB_CONTAINERS_AND_OBJECTS_INHERIT;
    let new = List::with(now.list, &[entry(who, rights, mode, inheritance)])?;
    worked(unsafe {
        SetNamedSecurityInfoW(
            now.name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            new.raw(),
            ptr::null(),
        )
    })
}
