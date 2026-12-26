use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignInStep {
    Start,
    GiveUp,
    Leave,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanState {
    Out,
    SigningIn,
    In { who: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanInfo {
    pub about: String,
    pub state: PlanState,
}

impl PlanState {
    pub fn is_in(&self) -> bool {
        matches!(self, Self::In { .. })
    }
}
