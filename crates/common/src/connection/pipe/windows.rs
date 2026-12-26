use std::io;

use interprocess::local_socket::{GenericNamespaced, Name, ToNsName};

pub const STAYS_AFTER_A_CRASH: bool = false;

pub fn full(name: &str) -> io::Result<Name<'_>> {
    name.to_ns_name::<GenericNamespaced>()
}
