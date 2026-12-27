use std::io;
use std::ptr;
use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::Storage::FileSystem::{READ_CONTROL, WRITE_DAC};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, CreateDesktopW, CreateWindowStationW, EnumDesktopWindows,
    GetProcessWindowStation, GetUserObjectInformationW, HDESK, OpenDesktopW,
    SetProcessWindowStation, UOI_NAME,
};
use windows_sys::Win32::System::SystemServices::MAXIMUM_ALLOWED;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongW, GetWindowTextW, GetWindowThreadProcessId, WS_VISIBLE,
};

use crate::project::commands::project_lock::windows::access::rights::{List, keep_out_of};
use crate::project::commands::project_lock::windows::access::sid::{SYSTEM, Sid};
use crate::project::commands::project_lock::windows::access::token::own_user;
use crate::project::commands::project_lock::windows::{done, wide};

const NAME: &str = "ferris";
const OF_THE_USER: &str = "Default";
const LONGEST: usize = 256;

static MADE: Mutex<Option<&'static Desktop>> = Mutex::new(None);

pub struct Desktop {
    pub name: Vec<u16>,
    desktop: usize,
}

pub fn of_all_commands(all_commands: &Sid) -> io::Result<&'static Desktop> {
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(made) = *made {
        return Ok(made);
    }
    keep_out_of_the_users(all_commands)?;
    let new = Box::leak(Box::new(make(all_commands)?));
    Ok(made.insert(new))
}

fn keep_out_of_the_users(all_commands: &Sid) -> io::Result<()> {
    keep_out_of(all_commands, unsafe { GetProcessWindowStation() })?;
    let (name, rights) = (wide(OF_THE_USER), READ_CONTROL | WRITE_DAC);
    let desktop = unsafe { OpenDesktopW(name.as_ptr(), 0, 0, rights) };
    if desktop.is_null() {
        return Err(io::Error::last_os_error());
    }
    let kept = keep_out_of(all_commands, desktop);
    unsafe { CloseDesktop(desktop) };
    kept
}

fn make(all_commands: &Sid) -> io::Result<Desktop> {
    let list = List::everything_for(&[&own_user()?, &Sid::read(SYSTEM)?, all_commands])?;
    let mut whole = list.whole()?;
    let only_them = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: (&raw mut whole).cast(),
        bInheritHandle: 0,
    };
    let of_the_user = unsafe { GetProcessWindowStation() };
    let station = unsafe { CreateWindowStationW(ptr::null(), 0, MAXIMUM_ALLOWED, &only_them) };
    if station.is_null() {
        return Err(io::Error::last_os_error());
    }
    done(unsafe { SetProcessWindowStation(station) })?;
    let name = wide(NAME);
    let desktop = unsafe {
        CreateDesktopW(
            name.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            MAXIMUM_ALLOWED,
            &only_them,
        )
    };
    let failed = desktop.is_null().then(io::Error::last_os_error);
    done(unsafe { SetProcessWindowStation(of_the_user) })?;
    if let Some(why) = failed {
        return Err(why);
    }
    let mut name = [0u16; LONGEST];
    let size = size_of_val(&name) as u32;
    let room = name.as_mut_ptr().cast();
    done(unsafe { GetUserObjectInformationW(station, UOI_NAME, room, size, ptr::null_mut()) })?;
    let station = name.into_iter().take_while(|c| *c != 0);
    let desktop_in = [u16::from(b'\\')].into_iter().chain(wide(NAME));
    Ok(Desktop {
        name: station.chain(desktop_in).collect(),
        desktop: desktop.expose_provenance(),
    })
}

struct Search<'a> {
    family: &'a [usize],
    title: Option<String>,
}

impl Desktop {
    pub fn window_of(&self, family: &[usize]) -> Option<String> {
        let desktop: HDESK = ptr::with_exposed_provenance_mut(self.desktop);
        let mut search = Search {
            family,
            title: None,
        };
        let with = (&raw mut search).expose_provenance().cast_signed();
        unsafe { EnumDesktopWindows(desktop, Some(look_at), with) };
        search.title
    }
}

unsafe extern "system" fn look_at(window: HWND, search: LPARAM) -> i32 {
    let search: *mut Search<'_> = ptr::with_exposed_provenance_mut(search.cast_unsigned());
    let search = unsafe { &mut *search };
    let mut program = 0;
    unsafe { GetWindowThreadProcessId(window, &raw mut program) };
    let style = unsafe { GetWindowLongW(window, GWL_STYLE) }.cast_unsigned();
    let is_seen = style & WS_VISIBLE != 0;
    if !is_seen || !search.family.contains(&(program as usize)) {
        return 1;
    }
    let mut title = [0u16; LONGEST];
    let length = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    let title = title.get(..length as usize).unwrap_or_default();
    search.title = Some(String::from_utf16_lossy(title));
    0
}
