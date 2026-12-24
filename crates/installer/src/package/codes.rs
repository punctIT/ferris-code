use sha2::{Digest, Sha256};

pub(super) fn new_code() -> Result<String, String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(code(bytes))
}

pub(super) fn lasting_code(product: &str, part: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(product);
    hash.update(part);
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash.finalize()[..16]);
    code(bytes)
}

fn code(mut bytes: [u8; 16]) -> String {
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let part = |from: usize, to: usize| -> String {
        let part = &bytes[from..to];
        part.iter().map(|byte| format!("{byte:02X}")).collect()
    };
    let parts = [
        part(0, 4),
        part(4, 6),
        part(6, 8),
        part(8, 10),
        part(10, 16),
    ];
    format!("{{{}}}", parts.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_looks_as_windows_wants_it() {
        assert_eq!(code([0xff; 16]), "{FFFFFFFF-FFFF-4FFF-BFFF-FFFFFFFFFFFF}");
        assert_eq!(lasting_code("one", "App"), lasting_code("one", "App"));
        assert_ne!(lasting_code("one", "App"), lasting_code("two", "App"));
        assert_ne!(new_code().unwrap(), new_code().unwrap());
    }
}
