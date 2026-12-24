use std::collections::HashMap;

use miniz_oxide::inflate::decompress_to_vec_with_limit;

const END: &[u8; 4] = b"PK\x05\x06";
const ENTRY: &[u8; 4] = b"PK\x01\x02";
const PART: &[u8; 4] = b"PK\x03\x04";
const LONGEST_END: usize = 65_557;
const MOST_PARTS: usize = 20_000;
const BIGGEST_PART: usize = 64 * 1024 * 1024;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;

pub struct Package<'a> {
    bytes: &'a [u8],
    parts: HashMap<String, Part>,
}

struct Part {
    method: u16,
    packed: usize,
    header: usize,
}

fn short(bytes: &[u8], at: usize) -> Option<u16> {
    let pair = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(pair.try_into().ok()?))
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    let four = bytes.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_le_bytes(four.try_into().ok()?)).ok()
}

fn starts_with(bytes: &[u8], at: usize, mark: &[u8]) -> bool {
    bytes.get(at..).is_some_and(|rest| rest.starts_with(mark))
}

impl<'a> Package<'a> {
    pub fn open(bytes: &'a [u8]) -> Option<Self> {
        let from = bytes.len().saturating_sub(LONGEST_END);
        let end = bytes[from..].windows(END.len()).rposition(|w| w == END)? + from;
        let count = usize::from(short(bytes, end + 10)?).min(MOST_PARTS);
        let mut at = long(bytes, end + 16)?;
        let mut parts = HashMap::with_capacity(count);
        for _ in 0..count {
            if !starts_with(bytes, at, ENTRY) {
                return None;
            }
            let name = usize::from(short(bytes, at + 28)?);
            let more = usize::from(short(bytes, at + 30)?) + usize::from(short(bytes, at + 32)?);
            let written = bytes.get(at + 46..at + 46 + name)?;
            let part = Part {
                method: short(bytes, at + 10)?,
                packed: long(bytes, at + 20)?,
                header: long(bytes, at + 42)?,
            };
            parts.insert(String::from_utf8_lossy(written).into_owned(), part);
            at += 46 + name + more;
        }
        Some(Self { bytes, parts })
    }

    pub fn read(&self, name: &str) -> Option<String> {
        let part = self.parts.get(name)?;
        let bytes = self.bytes;
        if !starts_with(bytes, part.header, PART) {
            return None;
        }
        let skipped = usize::from(short(bytes, part.header + 26)?)
            + usize::from(short(bytes, part.header + 28)?);
        let start = part.header + 30 + skipped;
        let packed = bytes.get(start..start.checked_add(part.packed)?)?;
        let whole = match part.method {
            STORED => packed.to_vec(),
            DEFLATED => decompress_to_vec_with_limit(packed, BIGGEST_PART).ok()?,
            _ => return None,
        };
        String::from_utf8(whole).ok()
    }
}

#[cfg(test)]
pub(in crate::project::documents) fn pack(files: &[(&str, &str)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut entries = Vec::new();
    for (i, (name, text)) in files.iter().enumerate() {
        let squeezed = i % 2 == 0;
        let data = if squeezed {
            miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 6)
        } else {
            text.as_bytes().to_vec()
        };
        let method = if squeezed { DEFLATED } else { STORED };
        let header = bytes.len() as u32;
        let about = |out: &mut Vec<u8>| {
            out.extend(method.to_le_bytes());
            out.extend([0; 8]);
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((text.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
        };
        bytes.extend(PART);
        bytes.extend([20, 0, 0, 0]);
        about(&mut bytes);
        bytes.extend([0; 2]);
        bytes.extend(name.as_bytes());
        bytes.extend(&data);
        entries.extend(ENTRY);
        entries.extend([20, 0, 20, 0, 0, 0]);
        about(&mut entries);
        entries.extend([0; 12]);
        entries.extend(header.to_le_bytes());
        entries.extend(name.as_bytes());
    }
    let start = bytes.len() as u32;
    let count = files.len() as u16;
    bytes.extend(&entries);
    bytes.extend(END);
    bytes.extend([0; 4]);
    bytes.extend(count.to_le_bytes());
    bytes.extend(count.to_le_bytes());
    bytes.extend((entries.len() as u32).to_le_bytes());
    bytes.extend(start.to_le_bytes());
    bytes.extend([0; 2]);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_read_by_name() {
        let long = "words ".repeat(500);
        let bytes = pack(&[("a/one.xml", &long), ("two.xml", "short")]);
        let package = Package::open(&bytes).unwrap();
        assert_eq!(package.read("a/one.xml").as_deref(), Some(long.as_str()));
        assert_eq!(package.read("two.xml").as_deref(), Some("short"));
        assert_eq!(package.read("three.xml"), None);
    }

    #[test]
    fn half_a_package_never_panics() {
        let bytes = pack(&[("one.xml", "some words"), ("two.xml", "more")]);
        for end in 0..bytes.len() - 2 {
            assert!(Package::open(&bytes[..end]).is_none());
        }
        for at in 0..bytes.len() {
            let mut broken = bytes.clone();
            broken[at] ^= 0xff;
            if let Some(package) = Package::open(&broken) {
                let _ = (package.read("one.xml"), package.read("two.xml"));
            }
        }
    }
}
