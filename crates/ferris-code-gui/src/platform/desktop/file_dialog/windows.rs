use std::thread;

pub fn can_open() -> bool {
    true
}

pub fn start(ask: impl FnOnce() + Send + 'static) {
    thread::spawn(ask);
}
