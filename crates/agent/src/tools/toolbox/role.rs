use std::sync::Arc;

use crate::subagent::Crew;
use crate::tools::Allowed;

#[derive(Debug, Clone, Default)]
pub enum Role {
    #[default]
    Alone,
    Lead(Arc<Crew>),
    Helper(Allowed),
}

impl Role {
    pub(super) fn talks_to_the_user(&self) -> bool {
        !matches!(self, Self::Helper(_))
    }

    pub(super) fn may_use(&self, tool: &str) -> bool {
        match self {
            Self::Alone | Self::Lead(_) => true,
            Self::Helper(allowed) => allowed.has(tool),
        }
    }
}
