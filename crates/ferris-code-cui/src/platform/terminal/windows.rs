use appcui::backend::Type;
use appcui::graphics::Size;

pub fn backend() -> Type {
    Type::WindowsVT
}

pub fn watch_its_size(_: impl Fn() + Send + 'static) {}

pub fn keep_its_size(_: Size) {}
