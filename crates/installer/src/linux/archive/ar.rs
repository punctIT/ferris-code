const START: &[u8] = b"!<arch>\n";

pub fn pack(files: &[(&str, Vec<u8>)], time: u64) -> Vec<u8> {
    let mut packed = START.to_vec();
    for (name, bytes) in files {
        let size = bytes.len();
        let head = format!(
            "{name:<16}{time:<12}{:<6}{:<6}{:<8}{size:<10}`\n",
            0, 0, "100644"
        );
        packed.extend(head.bytes());
        packed.extend(bytes);
        if size % 2 == 1 {
            packed.push(b'\n');
        }
    }
    packed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_start_at_even_places() {
        let packed = pack(&[("one", b"abc".to_vec()), ("two", b"de".to_vec())], 7);
        assert_eq!(packed.len(), 8 + 60 + 4 + 60 + 2);
        assert!(packed[8..].starts_with(b"one             7           0     0     100644  3"));
        assert_eq!(&packed[66..72], b"`\nabc\n");
        assert!(packed[72..].starts_with(b"two "));
    }
}
