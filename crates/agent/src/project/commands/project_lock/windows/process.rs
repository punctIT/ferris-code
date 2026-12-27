use std::fs::{File, OpenOptions};
use std::io;
use std::marker::PhantomData;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::process::Command;
use std::ptr;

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

use crate::project::commands::process::system::Family;
use crate::project::commands::project_lock::windows::folder::Folder;
use crate::project::commands::project_lock::windows::given::{environment, line};
use crate::project::commands::project_lock::windows::room::Room;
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
    room: &Room,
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
    let mut desktop = room.desktop();
    let startup = STARTUPINFOEXW {
        StartupInfo: STARTUPINFOW {
            cb: size_of::<STARTUPINFOEXW>() as u32,
            lpDesktop: desktop.as_mut_ptr(),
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
    let environment = environment(command, &folder);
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
    let family = Family::of(&locked).and_then(|family| {
        room.shut(&family)?;
        Ok(family)
    });
    let family = family.inspect_err(|_| {
        unsafe { TerminateProcess(locked.as_raw_handle(), 1) };
    })?;
    if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
        return Err(io::Error::last_os_error());
    }
    drop::<File>(input);
    Ok((locked, family))
}

struct Passed<'a> {
    list: Vec<usize>,
    _with: PhantomData<&'a ()>,
}

impl<'a> Passed<'a> {
    fn new(handles: &'a [HANDLE]) -> io::Result<Self> {
        let mut size = 0;
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &raw mut size) };
        let mut list = vec![0usize; size.div_ceil(size_of::<usize>())];
        done(unsafe {
            InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), 1, 0, &raw mut size)
        })?;
        let mut passed = Self {
            list,
            _with: PhantomData,
        };
        done(unsafe {
            UpdateProcThreadAttribute(
                passed.raw(),
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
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

impl Drop for Passed<'_> {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.raw()) };
    }
}
