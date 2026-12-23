use std::path::Path;
use std::sync::{Arc, Weak};

use crate::pictures::Album;
use crate::project::files::Seen;
use crate::project::workspace::Boundary;

pub struct Scene<'a> {
    pub boundary: &'a Boundary,
    pub path: &'a Path,
    pub seen: &'a Seen,
    pub album: &'a Album,
    pub most_bytes: usize,
    pub wanted: Wanted,
}

#[derive(Debug, Clone)]
pub struct Wanted(Weak<()>);

impl Wanted {
    pub fn new() -> (Arc<()>, Self) {
        let held = Arc::new(());
        let wanted = Self(Arc::downgrade(&held));
        (held, wanted)
    }

    pub(in crate::tools) fn is_over(&self) -> bool {
        self.0.strong_count() == 0
    }
}
