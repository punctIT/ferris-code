use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCP_STATE_SYN_SENT, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
    TCP_TABLE_OWNER_PID_CONNECTIONS,
};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};

use crate::project::commands::Reach;
use crate::project::commands::project_lock::Wish;

const MORE_ROOM: usize = 32;
const LONGEST_PATH: usize = 1024;
const SPEAK_THROUGH_WINDOWS: [&str; 6] = [
    "cargo.exe",
    "curl.exe",
    "dotnet.exe",
    "nuget.exe",
    "powershell.exe",
    "pwsh.exe",
];

struct Knock {
    program: u32,
    at: IpAddr,
}

pub fn reached_for_by(family: &[usize]) -> Option<Wish> {
    let mut knocks = knocks();
    let knock = knocks.find(|knock| {
        family.contains(&(knock.program as usize)) && !knock.at.to_canonical().is_loopback()
    })?;
    let program = name_of(knock.program);
    let only_outside = SPEAK_THROUGH_WINDOWS.contains(&program.as_str());
    Some(Wish {
        needs: if only_outside {
            Reach::Everything
        } else {
            Reach::Online
        },
        tried: format!("{program} tried to reach {}", knock.at),
    })
}

fn knocks() -> impl Iterator<Item = Knock> {
    let old = rows::<MIB_TCPROW_OWNER_PID>(AF_INET).into_iter();
    let old = old.filter(|row| row.dwState == MIB_TCP_STATE_SYN_SENT as u32);
    let old = old.map(|row| Knock {
        program: row.dwOwningPid,
        at: Ipv4Addr::from(row.dwRemoteAddr.to_ne_bytes()).into(),
    });
    let new = rows::<MIB_TCP6ROW_OWNER_PID>(AF_INET6).into_iter();
    let new = new.filter(|row| row.dwState == MIB_TCP_STATE_SYN_SENT as u32);
    old.chain(new.map(|row| Knock {
        program: row.dwOwningPid,
        at: Ipv6Addr::from(row.ucRemoteAddr).into(),
    }))
}

fn rows<Row: Copy>(kind: u16) -> Vec<Row> {
    let (kind, what) = (u32::from(kind), TCP_TABLE_OWNER_PID_CONNECTIONS);
    let mut size = 0;
    unsafe { GetExtendedTcpTable(ptr::null_mut(), &raw mut size, 0, kind, what, 0) };
    let mut table = vec![0u32; size as usize / 4 + MORE_ROOM * size_of::<Row>() / 4];
    size = (table.len() * 4) as u32;
    let into = table.as_mut_ptr().cast();
    let result = unsafe { GetExtendedTcpTable(into, &raw mut size, 0, kind, what, 0) };
    let Some((count, rows)) = table.split_first().filter(|_| result == ERROR_SUCCESS) else {
        return Vec::new();
    };
    let count = (*count as usize).min(size_of_val(rows) / size_of::<Row>());
    let first = rows.as_ptr().cast::<Row>();
    (0..count)
        .map(|place| unsafe { first.add(place).read_unaligned() })
        .collect()
}

fn name_of(program: u32) -> String {
    let mut name = [0u16; LONGEST_PATH];
    let mut length = name.len() as u32;
    let open = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, program) };
    if open.is_null() {
        return "It".into();
    }
    let room = name.as_mut_ptr();
    unsafe {
        QueryFullProcessImageNameW(open, PROCESS_NAME_WIN32, room, &raw mut length);
        CloseHandle(open);
    }
    let path = String::from_utf16_lossy(&name[..length as usize]);
    path.rsplit('\\').next().unwrap_or_default().to_lowercase()
}
