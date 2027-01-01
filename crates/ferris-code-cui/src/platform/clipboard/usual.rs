use appcui::system::Clipboard;

pub fn copy(text: &str) -> bool {
    Clipboard::set_text(text);
    true
}

pub fn paste() -> Option<String> {
    Clipboard::text()
}
