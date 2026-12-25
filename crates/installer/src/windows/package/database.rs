use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, FILETIME,
};
use windows_sys::Win32::System::ApplicationInstallationAndServicing::{
    MSIDBOPEN_CREATE, MSIDBOPEN_READONLY, MSIHANDLE, MsiCloseHandle, MsiCreateRecord,
    MsiDatabaseCommit, MsiDatabaseOpenViewW, MsiFormatRecordW, MsiGetLastErrorRecord,
    MsiGetSummaryInformationW, MsiOpenDatabaseW, MsiRecordGetStringW, MsiRecordSetInteger,
    MsiRecordSetStreamW, MsiRecordSetStringW, MsiSummaryInfoPersist, MsiSummaryInfoSetPropertyW,
    MsiViewExecute, MsiViewFetch,
};

use crate::windows::wide_text::wide;

const NUMBER: u32 = 3;
const SHORT: u32 = 2;
const TEXT: u32 = 30;
const CODE_PAGE: u32 = 1;

pub(super) enum Cell {
    Text(String),
    Number(i32),
    File(PathBuf),
    Empty,
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i32> for Cell {
    fn from(number: i32) -> Self {
        Self::Number(number)
    }
}

struct Handle(MSIHANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { MsiCloseHandle(self.0) };
    }
}

pub(crate) struct Database(Handle);

impl Database {
    pub(super) fn create(path: &Path) -> Result<Self, String> {
        Self::with(path, MSIDBOPEN_CREATE)
    }

    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        Self::with(path, MSIDBOPEN_READONLY)
    }

    fn with(path: &Path, how: *const u16) -> Result<Self, String> {
        let mut database = 0;
        let code = unsafe { MsiOpenDatabaseW(wide(path).as_ptr(), how, &mut database) };
        check(code, &path.display().to_string())?;
        Ok(Self(Handle(database)))
    }

    pub(super) fn run(&self, query: &str, cells: &[Cell]) -> Result<(), String> {
        self.view(query, cells).map(drop)
    }

    pub(crate) fn first(&self, query: &str) -> Result<Option<String>, String> {
        let view = self.view(query, &[])?;
        let mut record = 0;
        match unsafe { MsiViewFetch(view.0, &mut record) } {
            ERROR_NO_MORE_ITEMS => Ok(None),
            code => {
                check(code, query)?;
                text(&Handle(record)).map(Some)
            }
        }
    }

    fn view(&self, query: &str, cells: &[Cell]) -> Result<Handle, String> {
        let mut view = 0;
        let code = unsafe { MsiDatabaseOpenViewW(self.0.0, wide(query).as_ptr(), &mut view) };
        check(code, query)?;
        let view = Handle(view);
        let record = Handle(unsafe { MsiCreateRecord(cells.len() as u32) });
        for (place, cell) in (1..).zip(cells) {
            let code = match cell {
                Cell::Empty => ERROR_SUCCESS,
                Cell::Number(number) => unsafe { MsiRecordSetInteger(record.0, place, *number) },
                Cell::Text(text) => unsafe {
                    MsiRecordSetStringW(record.0, place, wide(text).as_ptr())
                },
                Cell::File(path) => unsafe {
                    MsiRecordSetStreamW(record.0, place, wide(path).as_ptr())
                },
            };
            check(code, query)?;
        }
        check(unsafe { MsiViewExecute(view.0, record.0) }, query)?;
        Ok(view)
    }

    pub(super) fn describe(&self, about: &[(u32, Cell)]) -> Result<(), String> {
        let mut summary = 0;
        let count = about.len() as u32 + 1;
        let code = unsafe { MsiGetSummaryInformationW(self.0.0, null(), count, &mut summary) };
        check(code, "summary")?;
        let summary = Handle(summary);
        let set = |place, kind, number, text: *const u16| unsafe {
            let no_date: *mut FILETIME = null_mut();
            MsiSummaryInfoSetPropertyW(summary.0, place, kind, number, no_date, text)
        };
        check(set(CODE_PAGE, SHORT, 1252, null()), "summary")?;
        for (place, cell) in about {
            let code = match cell {
                Cell::Number(number) => set(*place, NUMBER, *number, null()),
                Cell::Text(text) => set(*place, TEXT, 0, wide(text).as_ptr()),
                Cell::File(_) | Cell::Empty => ERROR_SUCCESS,
            };
            check(code, "summary")?;
        }
        check(unsafe { MsiSummaryInfoPersist(summary.0) }, "summary")
    }

    pub(super) fn save(self) -> Result<(), String> {
        check(unsafe { MsiDatabaseCommit(self.0.0) }, "save")
    }
}

fn text(record: &Handle) -> Result<String, String> {
    read(|buffer, size| unsafe { MsiRecordGetStringW(record.0, 1, buffer, size) })
}

pub(crate) fn read(get: impl Fn(*mut u16, *mut u32) -> u32) -> Result<String, String> {
    let mut buffer = vec![0; 256];
    loop {
        let mut size = buffer.len() as u32;
        match get(buffer.as_mut_ptr(), &mut size) {
            ERROR_MORE_DATA => buffer.resize(size as usize + 1, 0),
            ERROR_SUCCESS => return Ok(String::from_utf16_lossy(&buffer[..size as usize])),
            code => return Err(format!("error {code}")),
        }
    }
}

fn check(code: u32, what: &str) -> Result<(), String> {
    if code == ERROR_SUCCESS {
        return Ok(());
    }
    let why = Handle(unsafe { MsiGetLastErrorRecord() });
    let why = read(|buffer, size| unsafe { MsiFormatRecordW(0, why.0, buffer, size) });
    Err(format!("{what}: error {code}. {}", why.unwrap_or_default()))
}
