use serde::{Deserialize, Serialize};

use crate::Origin;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub hint: Option<String>,
    pub origin: Origin,
    pub file: Option<String>,
}
