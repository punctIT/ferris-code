use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::path::Path;
use std::process::Command;
use std::{env, ptr};

use windows_sys::Win32::Foundation::{
    HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, INFINITE,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES,
    STARTUPINFOEXW, STARTUPINFOW, TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
};

use crate::project::commands::process::process_group::Family;
use crate::project::commands::project_lock::windows::folder::Folder;
use crate::project::commands::project_lock::windows::{done, wide};

pub struct Locked {
    process: OwnedHandle,
    _git: Option<File>,
}

impl Locked {
    pub fn wait(&self) -> io::Result<i32> {
        let mut code = 0;
        if unsafe { WaitForSingleObject(self.process.as_raw_handle(), INFINITE) } != WAIT_OBJECT_0 {
            return Err(io::Error::last_os_error());
        }
        done(unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &raw mut code) })?;
        Ok(code as i32)
    }
}

impl AsRawHandle for Locked {
    fn as_raw_handle(&self) -> RawHandle {
        self.process.as_raw_handle()
    }
}

pub fn start(
    command: &Command,
    folder: Folder,
    output: &io::PipeWriter,
    token: &OwnedHandle,
) -> io::Result<(Locked, Family)> {
    let input = OpenOptions::new().read(true).open("NUL")?;
    let output = output.try_clone()?;
    let handles = [input.as_raw_handle(), output.as_raw_handle()];
    for handle in handles {
        done(unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) })?;
    }
    let mut passed = Passed::new(&handles)?;
    let startup = STARTUPINFOEXW {
        StartupInfo: STARTUPINFOW {
            cb: size_of::<STARTUPINFOEXW>() as u32,
            dwFlags: STARTF_USESTDHANDLES,
            hStdInput: input.as_raw_handle(),
            hStdOutput: output.as_raw_handle(),
            hStdError: output.as_raw_handle(),
            ..Default::default()
        },
        lpAttributeList: passed.raw(),
    };
    let program = wide(command.get_program());
    let mut line = line(command);
    let environment = environment(command, &folder.scratch);
    let place = command.get_current_dir().map(wide);
    let mut made = PROCESS_INFORMATION::default();
    done(unsafe {
        CreateProcessAsUserW(
            token.as_raw_handle(),
            program.as_ptr(),
            line.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            1,
            CREATE_NO_WINDOW
                | CREATE_SUSPENDED
                | CREATE_UNICODE_ENVIRONMENT
                | EXTENDED_STARTUPINFO_PRESENT,
            environment.as_ptr().cast(),
            place.as_ref().map_or(ptr::null(), |place| place.as_ptr()),
            &raw const startup.StartupInfo,
            &raw mut made,
        )
    })?;
    let locked = Locked {
        process: unsafe { OwnedHandle::from_raw_handle(made.hProcess) },
        _git: folder.git,
    };
    let thread = unsafe { OwnedHandle::from_raw_handle(made.hThread) };
    let family = Family::of(&locked).inspect_err(|_| {
        unsafe { TerminateProcess(locked.as_raw_handle(), 1) };
    })?;
    if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
        return Err(io::Error::last_os_error());
    }
    drop::<File>(input);
    Ok((locked, family))
}

struct Passed {
    list: Vec<usize>,
    _handles: Box<[HANDLE]>,
}

impl Passed {
    fn new(handles: &[HANDLE]) -> io::Result<Self> {
        let handles: Box<[HANDLE]> = handles.into();
        let mut size = 0;
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &raw mut size) };
        let mut list = vec![0usize; size.div_ceil(size_of::<usize>())];
        done(unsafe {
            InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), 1, 0, &raw mut size)
        })?;
        let mut passed = Self {
            list,
            _handles: handles,
        };
        done(unsafe {
            UpdateProcThreadAttribute(
                passed.raw(),
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                passed._handles.as_ptr().cast(),
                size_of_val(&*passed._handles),
                ptr::null_mut(),
                ptr::null(),
            )
        })?;
        Ok(passed)
    }

    fn raw(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.list.as_mut_ptr().cast()
    }
}

impl Drop for Passed {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.raw()) };
    }
}

fn line(command: &Command) -> Vec<u16> {
    let mut line = Vec::new();
    add(&mut line, command.get_program(), true);
    for part in command.get_args() {
        line.push(u16::from(b' '));
        add(&mut line, part, false);
    }
    line.push(0);
    line
}

fn add(line: &mut Vec<u16>, part: &OsStr, always_quoted: bool) {
    const SPACE: u16 = b' ' as u16;
    const TAB: u16 = b'\t' as u16;
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    let part: Vec<u16> = part.encode_wide().collect();
    let has_space = part.iter().any(|&c| c == SPACE || c == TAB);
    let quoted = always_quoted || part.is_empty() || has_space;
    if quoted {
        line.push(QUOTE);
    }
    let mut slashes = 0;
    for c in part {
        if c == SLASH {
            slashes += 1;
        } else {
            if c == QUOTE {
                line.extend(std::iter::repeat_n(SLASH, slashes + 1));
            }
            slashes = 0;
        }
        line.push(c);
    }
    if quoted {
        line.extend(std::iter::repeat_n(SLASH, slashes));
        line.push(QUOTE);
    }
}

fn environment(command: &Command, scratch: &Path) -> Vec<u16> {
    let mut all: BTreeMap<OsString, (OsString, OsString)> = BTreeMap::new();
    let mut set = |name: OsString, value: OsString| {
        all.insert(name.to_ascii_uppercase(), (name, value));
    };
    for (name, value) in env::vars_os() {
        set(name, value);
    }
    for (name, value) in command.get_envs() {
        if let Some(value) = value {
            set(name.into(), value.into());
        }
    }
    for name in ["TEMP", "TMP"] {
        set(name.into(), scratch.into());
    }
    let mut block = Vec::new();
    for (name, value) in all.into_values() {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}
