use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use common::Concern;

use crate::project::workspace::{Place, may_hold_secrets};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    Read,
    Change,
}

#[derive(Debug, Default)]
pub struct Grants(Mutex<Vec<(PathBuf, Reach)>>);

impl Grants {
    pub fn add(&self, path: &Path, reach: Reach) {
        let mut allowed = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match allowed.iter_mut().find(|(known, _)| known == path) {
            Some((_, known)) => *known = reach.max(*known),
            None => allowed.push((path.to_owned(), reach)),
        }
    }

    fn any(&self, reach: Reach, covers: impl Fn(&Path) -> bool) -> bool {
        let allowed = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut enough = allowed.iter().filter(|(_, known)| *known >= reach);
        enough.any(|(path, _)| covers(path))
    }

    pub fn concern(&self, place: &Place, reach: Reach) -> Option<Concern> {
        let path = &place.path;
        if may_hold_secrets(path) && !self.any(reach, |known| known == path) {
            Some(Concern::MayHoldSecrets)
        } else if !place.inside && !self.any(reach, |known| path.starts_with(known)) {
            Some(Concern::OutsideFolder)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(path: &str, inside: bool) -> Place {
        Place {
            path: path.into(),
            inside,
        }
    }

    fn read(grants: &Grants, path: &str, inside: bool) -> Option<Concern> {
        grants.concern(&place(path, inside), Reach::Read)
    }

    const OUTSIDE: Option<Concern> = Some(Concern::OutsideFolder);
    const SECRETS: Option<Concern> = Some(Concern::MayHoldSecrets);

    #[test]
    fn only_the_outside_and_secrets_need_a_yes() {
        let grants = Grants::default();
        assert_eq!(read(&grants, "/app/src/main.rs", true), None);
        assert_eq!(read(&grants, "/other/a.rs", false), OUTSIDE);
        assert_eq!(read(&grants, "/app/.env", true), SECRETS);
        assert_eq!(read(&grants, "/other/.env", false), SECRETS);
    }

    #[test]
    fn a_yes_for_a_folder_covers_what_is_in_it_but_not_its_secrets() {
        let grants = Grants::default();
        grants.add(Path::new("/other/lib"), Reach::Read);
        assert_eq!(read(&grants, "/other/lib/a.rs", false), None);
        assert_eq!(read(&grants, "/other/library", false), OUTSIDE);
        assert_eq!(read(&grants, "/other", false), OUTSIDE);
        assert_eq!(read(&grants, "/other/lib/.env", false), SECRETS);
        grants.add(Path::new("/other/lib/.env"), Reach::Read);
        assert_eq!(read(&grants, "/other/lib/.env", false), None);
    }

    #[test]
    fn a_yes_for_reading_is_not_one_for_changing() {
        let grants = Grants::default();
        let file = place("/other/a.rs", false);
        grants.add(&file.path, Reach::Read);
        assert_eq!(grants.concern(&file, Reach::Change), OUTSIDE);
        grants.add(&file.path, Reach::Change);
        grants.add(&file.path, Reach::Read);
        assert_eq!(grants.concern(&file, Reach::Change), None);
        assert_eq!(grants.concern(&file, Reach::Read), None);
    }
}
