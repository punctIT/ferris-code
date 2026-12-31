use std::mem::size_of;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};

const PATIENCE: u32 = 10_000;
const LONGEST_PATH: usize = 32_768;
const HOW_TO_QUIT: &str =
    "Quit it from its menu next to the clock, or with Ctrl+Q in the terminal.";

struct Owned(HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub fn is_open(programs: &[PathBuf]) -> bool {
    let rights = PROCESS_QUERY_LIMITED_INFORMATION;
    programs.iter().any(|it| !copies(it, rights).is_empty())
}

pub fn close(programs: &[PathBuf]) -> Result<(), String> {
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
    for copy in programs.iter().flat_map(|it| copies(it, rights)) {
        unsafe { TerminateProcess(copy.0, 0) };
        if unsafe { WaitForSingleObject(copy.0, PATIENCE) } != WAIT_OBJECT_0 {
            return Err(format!("It didn't close. {HOW_TO_QUIT}"));
        }
    }
    match is_open(programs) {
        true => Err(format!("It is still open. {HOW_TO_QUIT}")),
        false => Ok(()),
    }
}

fn copies(app: &Path, rights: u32) -> Vec<Owned> {
    let Some(name) = app.file_name().map(|name| name.to_ascii_lowercase()) else {
        return Vec::new();
    };
    let same_name = processes().into_iter().filter(|(_, its)| *its == name);
    let open = same_name.filter_map(|(id, _)| {
        let process = unsafe { OpenProcess(rights, 0, id) };
        (!process.is_null()).then_some(Owned(process))
    });
    let is_it = |process: &Owned| {
        path_of(process).is_some_and(|path| path.as_os_str().eq_ignore_ascii_case(app))
    };
    open.filter(is_it).collect()
}

fn processes() -> Vec<(u32, std::ffi::OsString)> {
    let all = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if all == INVALID_HANDLE_VALUE {
        return Vec::new();
    }
    let all = Owned(all);
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = Vec::new();
    let mut more = unsafe { Process32FirstW(all.0, &mut entry) };
    while more != 0 {
        let length = entry.szExeFile.iter().position(|unit| *unit == 0);
        let name = &entry.szExeFile[..length.unwrap_or(entry.szExeFile.len())];
        let name = String::from_utf16_lossy(name).to_ascii_lowercase();
        found.push((entry.th32ProcessID, name.into()));
        more = unsafe { Process32NextW(all.0, &mut entry) };
    }
    found
}

fn path_of(process: &Owned) -> Option<PathBuf> {
    let mut path = vec![0; LONGEST_PATH];
    let mut size = path.len() as u32;
    let known = unsafe { QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut size) };
    (known != 0).then(|| String::from_utf16_lossy(&path[..size as usize]).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_program_from_the_same_folder_counts() {
        let this = std::env::current_exe().unwrap();
        let elsewhere = Path::new("C:\\elsewhere").join(this.file_name().unwrap());
        assert!(is_open(&[elsewhere.clone(), this]));
        assert!(!is_open(std::slice::from_ref(&elsewhere)));
        assert!(close(&[elsewhere]).is_ok());
    }
}
