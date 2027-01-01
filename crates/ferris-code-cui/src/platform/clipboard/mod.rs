#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod usual;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(not(target_os = "linux"))]
use usual as system;

pub fn copy(text: &str) -> bool {
    !text.is_empty() && system::copy(text)
}

pub fn paste() -> Option<String> {
    let text = system::paste()?.replace("\r\n", "\n").replace('\r', "\n");
    (!text.is_empty()).then_some(text)
}
