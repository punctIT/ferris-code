use std::io::{self, Write};

pub fn ring() {
    if cfg!(test) {
        return;
    }
    let mut out = io::stdout();
    let _ = out.write_all(b"\x07").and_then(|()| out.flush());
}
