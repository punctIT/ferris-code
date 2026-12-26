pub fn is_newer(offered: &str, than: &str) -> bool {
    match (numbers(offered), numbers(than)) {
        (Some(offered), Some(than)) => offered > than,
        _ => false,
    }
}

pub(super) fn plain(tag: &str) -> &str {
    let tag = tag.trim();
    tag.strip_prefix(['v', 'V']).unwrap_or(tag)
}

fn numbers(version: &str) -> Option<[u64; 3]> {
    let known = plain(version).split(['-', '+']).next()?;
    let mut numbers = [0; 3];
    let mut parts = known.split('.');
    for number in &mut numbers {
        match parts.next() {
            Some(part) => *number = part.parse().ok()?,
            None => break,
        }
    }
    parts.next().is_none().then_some(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_number_by_number() {
        for (offered, than) in [
            ("0.2.0", "0.1.0"),
            ("v0.1.10", "0.1.9"),
            ("1.0", "0.9.9"),
            ("V2", "1.99.99"),
        ] {
            assert!(is_newer(offered, than), "{offered} > {than}");
            assert!(!is_newer(than, offered), "{than} > {offered}");
        }
        for same in ["0.1.0", "v0.1", "0.1.0+build"] {
            assert!(!is_newer(same, "0.1.0"), "{same}");
        }
    }

    #[test]
    fn a_name_that_is_no_version_is_never_newer() {
        for odd in [
            "",
            "nightly",
            "v",
            "1.x",
            "1.2.3.4",
            "-1",
            "99999999999999999999",
        ] {
            assert!(!is_newer(odd, "0.1.0"), "{odd}");
        }
    }
}
