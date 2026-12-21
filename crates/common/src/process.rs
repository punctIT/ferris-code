//! Comenzile care rulează mai mult (un `cargo watch`, un server, un build lung).
//! Agentul le pornește în fundal; GUI-ul le arată în panoul din dreapta.

use serde::{Deserialize, Serialize};

/// Id-ul unui proces, unic în cadrul unei sesiuni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ProcessId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProcessStatus {
    Running,
    /// S-a terminat singur, cu acest cod de ieșire.
    Exited(i32),
    /// Oprit de utilizator sau de agent.
    Stopped,
}

impl ProcessStatus {
    pub fn is_running(self) -> bool {
        self == Self::Running
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    pub id: ProcessId,
    pub command: String,
    pub status: ProcessStatus,
    /// Cât a rulat până la momentul evenimentului (pentru cele care rulează, GUI-ul numără mai departe).
    pub elapsed_secs: u64,
    /// Ultimele linii scrise de proces.
    pub output: Vec<String>,
}

impl Process {
    /// Ultima linie care nu e goală, pentru rezumate.
    pub fn last_line(&self) -> Option<&str> {
        self.output
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_line_skips_blanks() {
        let p = Process {
            id: ProcessId(1),
            command: "cargo watch".into(),
            status: ProcessStatus::Running,
            elapsed_secs: 3,
            output: vec!["a".into(), "  b ".into(), "   ".into()],
        };
        assert_eq!(p.last_line(), Some("b"));
    }
}
