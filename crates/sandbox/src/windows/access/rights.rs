use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr;
use std::slice;

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, GENERIC_ALL, HANDLE, LocalFree, WIN32_ERROR};
use windows_sys::Win32::Security::Authorization::{
    ACCESS_MODE, DENY_ACCESS, EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW,
    GetSecurityInfo, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, SE_KERNEL_OBJECT, SE_OBJECT_TYPE,
    SE_REGISTRY_KEY, SE_WINDOW_OBJECT, SetEntriesInAclW, SetNamedSecurityInfoW, SetSecurityInfo,
    TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, GetAce,
    GetSecurityDescriptorControl, INHERIT_ONLY_ACE, InitializeSecurityDescriptor, NO_INHERITANCE,
    OBJECT_INHERIT_ACE, SE_DACL_AUTO_INHERITED, SE_DACL_PROTECTED, SECURITY_DESCRIPTOR,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT, SetFileSecurityW, SetSecurityDescriptorControl,
    SetSecurityDescriptorDacl,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_DELETE_CHILD, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    FILE_READ_ATTRIBUTES, FILE_TRAVERSE, READ_CONTROL, SYNCHRONIZE, WRITE_DAC, WRITE_OWNER,
};
use windows_sys::Win32::System::Registry::{HKEY, KEY_ALL_ACCESS};
use windows_sys::Win32::System::SystemServices::{ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE};

use crate::windows::access::sid::{CREATORS_GROUP, Sid};
use crate::windows::{done, wide};

const WORK: u32 = FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;
const READ: u32 = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;
const PASS: u32 = FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE;
const REVISION: u32 = 1;
const CHANGE: u32 = (FILE_GENERIC_WRITE & !(READ_CONTROL | SYNCHRONIZE))
    | DELETE
    | FILE_DELETE_CHILD
    | WRITE_DAC
    | WRITE_OWNER;

const KEPT_MARKS: u16 = SE_DACL_AUTO_INHERITED | SE_DACL_PROTECTED;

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

    pub fn whole(&self) -> io::Result<SECURITY_DESCRIPTOR> {
        let mut whole = SECURITY_DESCRIPTOR::default();
        let raw = (&raw mut whole).cast();
        done(unsafe { InitializeSecurityDescriptor(raw, REVISION) })?;
        done(unsafe { SetSecurityDescriptorDacl(raw, 1, self.raw(), 0) })?;
        Ok(whole)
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

pub fn let_read(who: &Sid, place: &Path) -> io::Result<()> {
    add(who, place, READ, GRANT_ACCESS)
}

pub fn lets_read(who: &Sid, place: &Path) -> io::Result<bool> {
    Ok(Rights::of(place)?.have(who, READ, GRANT_ACCESS))
}

pub fn let_read_new_ones(who: &Sid, folder: &Path) -> io::Result<()> {
    only_here(who, folder, READ, SUB_CONTAINERS_AND_OBJECTS_INHERIT)
}

pub fn let_pass(who: &Sid, folder: &Path) -> io::Result<()> {
    only_here(who, folder, PASS, NO_INHERITANCE)
}

pub fn lets_work(who: &Sid, folder: &Path) -> io::Result<bool> {
    let now = Rights::of(folder)?;
    Ok(now.have(who, WORK, GRANT_ACCESS))
}

pub fn keep_from_changing(who: &Sid, place: &Path) -> io::Result<()> {
    add(who, place, CHANGE, DENY_ACCESS)
}

pub fn keep_out_of(who: &Sid, screen: HANDLE) -> io::Result<()> {
    let none = entry(who, GENERIC_ALL, DENY_ACCESS, NO_INHERITANCE);
    of_an_open(screen, SE_WINDOW_OBJECT, who, &none)
}

pub fn keep_out_of_key(who: &Sid, key: HKEY) -> io::Result<()> {
    let none = entry(who, KEY_ALL_ACCESS, DENY_ACCESS, CONTAINER_INHERIT_ACE);
    of_an_open(key, SE_REGISTRY_KEY, who, &none)
}

pub fn let_make_names(who: &Sid, folder: HANDLE, rights: u32) -> io::Result<()> {
    let these = entry(who, rights, GRANT_ACCESS, NO_INHERITANCE);
    of_an_open(folder, SE_KERNEL_OBJECT, who, &these)
}

pub fn let_open_what_its_group_made(folder: HANDLE) -> io::Result<()> {
    let group = Sid::read(CREATORS_GROUP)?;
    let on_new_ones = OBJECT_INHERIT_ACE | INHERIT_ONLY_ACE;
    let everything = entry(&group, GENERIC_ALL, GRANT_ACCESS, on_new_ones);
    of_an_open(folder, SE_KERNEL_OBJECT, &group, &everything)
}

fn of_an_open(
    object: HANDLE,
    kind: SE_OBJECT_TYPE,
    who: &Sid,
    wanted: &EXPLICIT_ACCESS_W,
) -> io::Result<()> {
    let (mut list, mut whole) = (ptr::null_mut(), ptr::null_mut());
    worked(unsafe {
        GetSecurityInfo(
            object,
            kind,
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            &raw mut list,
            ptr::null_mut(),
            &raw mut whole,
        )
    })?;
    let whole = Freed(whole);
    if list.is_null() {
        return Err(io::Error::other("it is open to everybody"));
    }
    let now = Rights {
        name: Vec::new(),
        list,
        whole,
    };
    if now.have(who, wanted.grfAccessPermissions, wanted.grfAccessMode) {
        return Ok(());
    }
    let new = List::with(list, slice::from_ref(wanted))?;
    worked(unsafe {
        SetSecurityInfo(
            object,
            kind,
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            new.raw(),
            ptr::null(),
        )
    })
}

struct Rights {
    name: Vec<u16>,
    list: *mut ACL,
    whole: Freed,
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
        let whole = Freed(whole);
        if list.is_null() {
            return Err(io::Error::other("its disk keeps no rights for files"));
        }
        Ok(Self { name, list, whole })
    }

    fn kept_marks(&self) -> io::Result<u16> {
        let (mut marks, mut revision) = (0, 0);
        done(unsafe {
            GetSecurityDescriptorControl(self.whole.0, &raw mut marks, &raw mut revision)
        })?;
        Ok(marks & KEPT_MARKS)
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

fn only_here(who: &Sid, place: &Path, rights: u32, inheritance: u32) -> io::Result<()> {
    let now = Rights::of(place)?;
    if now.have(who, rights, GRANT_ACCESS) {
        return Ok(());
    }
    let new = List::with(now.list, &[entry(who, rights, GRANT_ACCESS, inheritance)])?;
    let mut whole = new.whole()?;
    let (raw, marks) = ((&raw mut whole).cast(), now.kept_marks()?);
    done(unsafe { SetSecurityDescriptorControl(raw, KEPT_MARKS, marks) })?;
    done(unsafe { SetFileSecurityW(now.name.as_ptr(), DACL_SECURITY_INFORMATION, raw) })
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
