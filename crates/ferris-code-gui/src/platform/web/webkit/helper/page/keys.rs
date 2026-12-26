use std::ffi::{c_char, c_int, c_uint};

use crate::platform::web::webkit::helper::library::Object;

pub const MOVE: c_int = 3;
pub const PRESS: c_int = 4;
pub const RELEASE: c_int = 7;
pub const KEY_DOWN: c_int = 8;
pub const KEY_UP: c_int = 9;
pub const FOCUS: c_int = 12;
pub const ESCAPE: c_uint = 0xff1b;
pub const ENTER: c_uint = 0xff0d;
pub const ENTER_ON_THE_KEYBOARD: u16 = 36;

#[repr(C)]
pub struct Start {
    pub kind: c_int,
    pub window: Object,
    pub is_sent: i8,
    pub time: c_uint,
}

#[repr(C)]
pub struct Motion {
    pub start: Start,
    pub x: f64,
    pub y: f64,
    pub axes: Object,
    pub state: c_uint,
    pub is_hint: i16,
    pub device: Object,
    pub x_on_screen: f64,
    pub y_on_screen: f64,
}

#[repr(C)]
pub struct Button {
    pub start: Start,
    pub x: f64,
    pub y: f64,
    pub axes: Object,
    pub state: c_uint,
    pub button: c_uint,
    pub device: Object,
    pub x_on_screen: f64,
    pub y_on_screen: f64,
}

#[repr(C)]
pub struct Key {
    pub start: Start,
    pub state: c_uint,
    pub value: c_uint,
    pub length: c_int,
    pub string: *mut c_char,
    pub code: u16,
    pub group: u8,
    pub is_modifier: c_uint,
}

#[repr(C)]
pub struct Focus {
    pub kind: c_int,
    pub window: Object,
    pub is_sent: i8,
    pub is_in: i16,
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use super::*;

    #[test]
    fn events_lie_in_memory_as_gdk_has_them() {
        assert_eq!(offset_of!(Start, is_sent), 16);
        assert_eq!(offset_of!(Start, time), 20);
        assert_eq!(
            (offset_of!(Motion, x), offset_of!(Motion, device)),
            (24, 56)
        );
        assert_eq!(
            (offset_of!(Button, x), offset_of!(Button, device)),
            (24, 56)
        );
        assert_eq!(
            (offset_of!(Button, button), offset_of!(Motion, is_hint)),
            (52, 52)
        );
        assert_eq!((offset_of!(Key, value), offset_of!(Key, code)), (28, 48));
        assert_eq!(offset_of!(Focus, is_in), 18);
    }
}
