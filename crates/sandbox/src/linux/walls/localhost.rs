use std::io;
use std::mem;

use libc::{AF_INET, IFF_RUNNING, IFF_UP, SIOCSIFFLAGS, SOCK_CLOEXEC, SOCK_DGRAM, c_char, ifreq};

const NAME: [u8; 2] = *b"lo";

pub fn wake() -> io::Result<()> {
    let mut wanted: ifreq = unsafe { mem::zeroed() };
    for (into, from) in wanted.ifr_name.iter_mut().zip(NAME) {
        *into = from as c_char;
    }
    wanted.ifr_ifru.ifru_flags = (IFF_UP | IFF_RUNNING) as i16;
    let asks = unsafe { libc::socket(AF_INET, SOCK_DGRAM | SOCK_CLOEXEC, 0) };
    if asks < 0 {
        return Err(io::Error::last_os_error());
    }
    let done = unsafe { libc::ioctl(asks, SIOCSIFFLAGS as _, &raw const wanted) };
    let failed = (done < 0).then(io::Error::last_os_error);
    unsafe { libc::close(asks) };
    failed.map_or(Ok(()), Err)
}
