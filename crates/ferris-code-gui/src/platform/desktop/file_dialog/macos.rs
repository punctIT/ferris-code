pub fn can_open() -> bool {
    true
}

pub fn start(ask: impl FnOnce() + Send + 'static) {
    ask();
}
