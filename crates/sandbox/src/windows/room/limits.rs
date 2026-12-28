use std::io;

use windows_sys::Win32::System::JobObjects::{
    JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_NET_RATE_CONTROL_ENABLE, JOB_OBJECT_NET_RATE_CONTROL_MAX_BANDWIDTH,
    JOB_OBJECT_UILIMIT_DESKTOP, JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
    JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES, JOB_OBJECT_UILIMIT_READCLIPBOARD,
    JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
    JOBOBJECT_BASIC_LIMIT_INFORMATION, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECT_NET_RATE_CONTROL_INFORMATION,
    JOBOBJECTINFOCLASS, JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation,
    JobObjectNetRateControlInformation, SetInformationJobObject,
};

use crate::family::Family;
use crate::windows::done;

const TOO_LITTLE_TO_CONNECT: u64 = 1;
const MOST_AT_ONCE: u32 = 512;

pub fn limit_how_many(family: &Family) -> io::Result<()> {
    let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
        BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
            LimitFlags: JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            ActiveProcessLimit: MOST_AT_ONCE,
            ..Default::default()
        },
        ..Default::default()
    };
    set(family, JobObjectExtendedLimitInformation, &limits)
}

pub fn keep_apart(family: &Family) -> io::Result<()> {
    let apart = JOBOBJECT_BASIC_UI_RESTRICTIONS {
        UIRestrictionsClass: JOB_OBJECT_UILIMIT_DESKTOP
            | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
            | JOB_OBJECT_UILIMIT_EXITWINDOWS
            | JOB_OBJECT_UILIMIT_GLOBALATOMS
            | JOB_OBJECT_UILIMIT_HANDLES
            | JOB_OBJECT_UILIMIT_READCLIPBOARD
            | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
            | JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
    };
    set(family, JobObjectBasicUIRestrictions, &apart)
}

pub fn keep_offline(family: &Family) -> io::Result<()> {
    let offline = JOBOBJECT_NET_RATE_CONTROL_INFORMATION {
        MaxBandwidth: TOO_LITTLE_TO_CONNECT,
        ControlFlags: JOB_OBJECT_NET_RATE_CONTROL_ENABLE
            | JOB_OBJECT_NET_RATE_CONTROL_MAX_BANDWIDTH,
        DscpTag: 0,
    };
    set(family, JobObjectNetRateControlInformation, &offline)
}

pub fn let_online(family: &Family) -> io::Result<()> {
    let online = JOBOBJECT_NET_RATE_CONTROL_INFORMATION::default();
    set(family, JobObjectNetRateControlInformation, &online)
}

fn set<T>(family: &Family, what: JOBOBJECTINFOCLASS, to: &T) -> io::Result<()> {
    let job = std::ptr::with_exposed_provenance_mut(family.job().handle().cast_unsigned());
    let (value, size) = ((&raw const *to).cast(), size_of::<T>() as u32);
    done(unsafe { SetInformationJobObject(job, what, value, size) })
}
