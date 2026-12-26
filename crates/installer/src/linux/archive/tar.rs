use std::collections::BTreeSet;

use crate::linux::archive::Item;

const BLOCK: usize = 512;
const LONGEST_NAME: usize = 100;
const FILE: u8 = b'0';
const FOLDER: u8 = b'5';
const OPEN_TO_ALL: u32 = 0o755;

fn folders(items: &[Item]) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for item in items {
        let mut path = item.path.as_str();
        while let Some((folder, _)) = path.rsplit_once('/') {
            if folder != "." {
                folders.insert(format!("{folder}/"));
            }
            path = folder;
        }
    }
    folders
}

fn head(name: &str, mode: u32, size: usize, kind: u8, time: u64) -> Result<[u8; BLOCK], String> {
    if name.len() > LONGEST_NAME {
        return Err(format!("{name} is too long a name"));
    }
    let mut head = [0; BLOCK];
    let mut put = |at: usize, what: &[u8]| head[at..at + what.len()].copy_from_slice(what);
    put(0, name.as_bytes());
    put(100, format!("{mode:07o}\0").as_bytes());
    put(108, b"0000000\0");
    put(116, b"0000000\0");
    put(124, format!("{size:011o}\0").as_bytes());
    put(136, format!("{time:011o}\0").as_bytes());
    put(148, b"        ");
    put(156, &[kind]);
    put(257, b"ustar\x0000");
    put(265, b"root");
    put(297, b"root");
    let sum: u32 = head.iter().map(|byte| u32::from(*byte)).sum();
    head[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    Ok(head)
}

pub fn pack(items: &[Item], time: u64) -> Result<Vec<u8>, String> {
    let mut packed = Vec::new();
    for folder in folders(items) {
        packed.extend(head(&folder, OPEN_TO_ALL, 0, FOLDER, time)?);
    }
    for item in items {
        packed.extend(head(&item.path, item.mode, item.bytes.len(), FILE, time)?);
        packed.extend(&item.bytes);
        packed.resize(packed.len().next_multiple_of(BLOCK), 0);
    }
    packed.resize(packed.len() + 2 * BLOCK, 0);
    Ok(packed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_come_before_what_is_in_them() {
        let items = [
            Item::program("./usr/bin/app", "run"),
            Item::file("./usr/share/doc/app/copyright", "MIT"),
        ];
        let packed = pack(&items, 1).unwrap();
        let names: Vec<_> = packed
            .chunks(BLOCK)
            .filter(|block| &block[257..262] == b"ustar")
            .map(|block| {
                let end = block.iter().position(|byte| *byte == 0).unwrap();
                String::from_utf8_lossy(&block[..end]).into_owned()
            })
            .collect();
        let expected = [
            "./usr/",
            "./usr/bin/",
            "./usr/share/",
            "./usr/share/doc/",
            "./usr/share/doc/app/",
            "./usr/bin/app",
            "./usr/share/doc/app/copyright",
        ];
        assert_eq!(names, expected);
        assert_eq!(packed.len() % BLOCK, 0);
    }

    #[test]
    fn a_name_that_does_not_fit_is_refused() {
        let item = Item::file("a".repeat(101), "");
        assert!(pack(&[item], 0).is_err());
    }
}
