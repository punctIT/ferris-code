use std::collections::BTreeSet;

use crate::project::git::program::Git;

const ASK: [&str; 6] = [
    "config",
    "-z",
    "--show-scope",
    "--includes",
    "--get-regexp",
    r"^filter\..*\.(clean|smudge|process)$",
];
const OF_THE_USER: [&str; 2] = ["system", "global"];
const KNOWN: [&str; 3] = [
    "git-lfs clean -- %f",
    "git-lfs smudge -- %f",
    "git-lfs filter-process",
];

pub fn defined_in(git: &Git) -> BTreeSet<String> {
    let told = git.run(&ASK).unwrap_or_default();
    named_in(&String::from_utf8_lossy(&told))
}

fn named_in(told: &str) -> BTreeSet<String> {
    let mut parts = told.split('\0');
    let mut found = BTreeSet::new();
    while let (Some(scope), Some(setting)) = (parts.next(), parts.next()) {
        let (name, program) = setting.split_once('\n').unwrap_or((setting, ""));
        if !OF_THE_USER.contains(&scope) && !KNOWN.contains(&program) {
            found.extend(name.rsplit_once('.').map(|(name, _)| name.to_owned()));
        }
    }
    found
}

pub fn switched_off(filters: &BTreeSet<String>) -> Vec<String> {
    let settings = filters.iter().flat_map(|name| {
        ["clean=", "smudge=", "process=", "required=false"].map(|end| format!("{name}.{end}"))
    });
    settings
        .flat_map(|setting| ["-c".to_owned(), setting])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_filters_of_the_project_are_switched_off() {
        let told = "global\0filter.mine.clean\nmine\0local\0filter.lfs.process\ngit-lfs filter-process\0local\0filter.a.b.smudge\nstrange %f\0";
        let found = named_in(told);
        assert_eq!(found, BTreeSet::from(["filter.a.b".to_owned()]));
        let off = switched_off(&found);
        assert_eq!(off.len(), 8);
        assert!(off.contains(&"filter.a.b.smudge=".to_owned()));
        assert!(named_in("").is_empty());
    }
}
