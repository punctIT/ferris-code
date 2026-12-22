use std::sync::Arc;

use crate::commands::Commands;
use crate::files::{Journal, Seen};
use crate::permission::Permissions;

#[derive(Debug, Clone, Default)]
pub struct Kit {
    pub permissions: Arc<Permissions>,
    pub seen: Arc<Seen>,
    pub journal: Arc<Journal>,
    pub commands: Arc<Commands>,
}
