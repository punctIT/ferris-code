pub(super) mod agent;
pub(super) mod origin;
pub(super) mod skill;

use serde::{Deserialize, Serialize};

use crate::{AgentInfo, SkillInfo};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prompts {
    pub skills: Vec<SkillInfo>,
    pub agents: Vec<AgentInfo>,
}
