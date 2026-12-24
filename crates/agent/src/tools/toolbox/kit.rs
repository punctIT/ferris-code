use std::sync::Arc;

use crate::permission::Permissions;
use crate::pictures::Album;
use crate::project::commands::Commands;
use crate::project::files::{Journal, Seen};
use crate::web::Panel;

#[derive(Debug, Clone, Default)]
pub struct Kit {
    pub permissions: Arc<Permissions>,
    pub seen: Arc<Seen>,
    pub journal: Arc<Journal>,
    pub commands: Arc<Commands>,
    pub album: Arc<Album>,
    pub panel: Arc<Panel>,
}

impl Kit {
    pub fn for_a_helper(&self) -> Self {
        Self {
            seen: Arc::default(),
            ..self.clone()
        }
    }

    pub fn for_a_side_chat(&self) -> Self {
        Self {
            permissions: Arc::default(),
            seen: Arc::default(),
            ..self.clone()
        }
    }
}
