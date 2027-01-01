use std::cell::RefCell;

use appcui::input::Key;

thread_local! {
    static PIECES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

pub fn letter(_: Key, character: char) -> Option<char> {
    PIECES.with_borrow_mut(|pieces| join(pieces, character))
}

fn join(pieces: &mut Vec<u8>, character: char) -> Option<char> {
    let bytes = u32::from(character).to_le_bytes();
    if bytes[0].is_ascii() {
        pieces.clear();
        return Some(character).filter(|c| !c.is_control());
    }
    pieces.extend(bytes.into_iter().take_while(|byte| *byte != 0));
    let letter = match str::from_utf8(pieces) {
        Err(error) if error.error_len().is_none() => return None,
        Err(_) => None,
        Ok(text) => text.chars().next(),
    };
    pieces.clear();
    letter
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pieces: &[&[u8]]) -> String {
        let mut kept = Vec::new();
        let piece = |bytes: &&[u8]| {
            let mut whole = [0; 4];
            whole[..bytes.len()].copy_from_slice(bytes);
            char::from_u32(u32::from_le_bytes(whole)).unwrap()
        };
        let pieces: Vec<char> = pieces.iter().map(piece).collect();
        let letters = pieces.into_iter().filter_map(|c| join(&mut kept, c));
        letters.collect()
    }

    #[test]
    fn letters_that_come_in_pieces_are_whole_again() {
        assert_eq!(read(&[&[0xC4], &[0x83]]), "ă");
        assert_eq!(read(&[&[0xC8], &[0x99], b"a", &[0xC8], &[0x9B]]), "șaț");
        assert_eq!(read(&[&[0xC3, 0xA2]]), "â");
        assert_eq!(read(&[&[0xE2, 0x82], &[0xAC]]), "€");
        assert_eq!(read(&[&[0xF0], &[0x9F], &[0x91], &[0x8D]]), "👍");
    }

    #[test]
    fn a_piece_that_stays_alone_spoils_nothing() {
        assert_eq!(read(&[&[0xC4], b"a", &[0x83], b"b"]), "ab");
        assert_eq!(read(&[&[0xC4], &[0xC4], b"c"]), "c");
        assert_eq!(read(&[&[3], b"d"]), "d");
    }
}
