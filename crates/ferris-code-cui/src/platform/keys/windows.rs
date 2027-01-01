use std::ptr;

use appcui::input::{Key, KeyCode, KeyModifier};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, HKL, ToUnicodeEx, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

const PRESSED: u8 = 0x80;
const LEAVE_THE_KEYBOARD_ALONE: u32 = 0x4;

pub fn letter(key: Key, character: char) -> Option<char> {
    let written = Some(character).filter(|c| !c.is_control());
    written.or_else(|| with_alt_gr(key))
}

fn with_alt_gr(key: Key) -> Option<char> {
    let is_alt_gr = key.modifier.contains(KeyModifier::Alt | KeyModifier::Ctrl);
    let code = code_of(key.code).filter(|_| is_alt_gr)?;
    let mut held = [0; 256];
    held[usize::from(VK_CONTROL)] = PRESSED;
    held[usize::from(VK_MENU)] = PRESSED;
    if key.modifier.contains(KeyModifier::Shift) {
        held[usize::from(VK_SHIFT)] = PRESSED;
    }
    let mut written = [0u16; 4];
    let count = unsafe {
        ToUnicodeEx(
            code,
            0,
            held.as_ptr(),
            written.as_mut_ptr(),
            written.len() as i32,
            LEAVE_THE_KEYBOARD_ALONE,
            layout(),
        )
    };
    let written = written.get(..usize::try_from(count).ok()?)?;
    let mut letters = char::decode_utf16(written.iter().copied());
    letters.next()?.ok().filter(|c| !c.is_control())
}

fn layout() -> HKL {
    unsafe {
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), ptr::null_mut());
        GetKeyboardLayout(thread)
    }
}

fn code_of(key: KeyCode) -> Option<u32> {
    let within = |first: KeyCode, last: KeyCode, start: char| {
        let place = (key as u32).checked_sub(first as u32)?;
        let is_within = key as u32 <= last as u32;
        is_within.then_some(start as u32 + place)
    };
    within(KeyCode::A, KeyCode::Z, 'A').or_else(|| within(KeyCode::N0, KeyCode::N9, '0'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_letters_and_digits_have_a_code_here() {
        assert_eq!(code_of(KeyCode::A), Some(0x41));
        assert_eq!(code_of(KeyCode::Z), Some(0x5A));
        assert_eq!(code_of(KeyCode::N7), Some(0x37));
        assert_eq!(code_of(KeyCode::Space), None);
    }

    #[test]
    fn a_shortcut_is_not_a_letter() {
        assert_eq!(
            letter(Key::new(KeyCode::C, KeyModifier::Ctrl), '\u{3}'),
            None
        );
        assert_eq!(letter(Key::new(KeyCode::C, KeyModifier::Alt), '\0'), None);
    }
}
