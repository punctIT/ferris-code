pub fn best<T>(all: impl Iterator<Item = T>, typed: &str, name: impl Fn(&T) -> &str) -> Vec<T> {
    let ranked = all.filter_map(|entry| Some((rank(name(&entry), typed)?, entry)));
    let mut found: Vec<(u8, T)> = ranked.collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, entry)| entry).collect()
}

fn rank(name: &str, typed: &str) -> Option<u8> {
    let (name, typed) = (name.to_lowercase(), typed.to_lowercase());
    let at = name.find(&typed)?;
    Some(match &name[..at] {
        "" => 0,
        before if before.ends_with(['-', '_', ':', '.']) => 1,
        _ => 2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_starts_with_it_comes_first() {
        let names = ["prepare", "code-review", "Review", "search"];
        let found = best(names.into_iter(), "re", |name| name);
        assert_eq!(found, ["Review", "code-review", "prepare"]);
        assert_eq!(best(names.into_iter(), "", |name| name), names);
        assert!(best(names.into_iter(), "x", |name| name).is_empty());
    }
}
