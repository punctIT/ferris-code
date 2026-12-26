use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ProcessId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProcessStatus {
    Running,
    Exited(i32),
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
    pub elapsed_secs: u64,
    pub is_awaited: bool,
    pub output: Vec<String>,
}

impl Process {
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
            is_awaited: false,
            id: ProcessId(1),
            command: "cargo watch".into(),
            status: ProcessStatus::Running,
            elapsed_secs: 3,
            output: vec!["a".into(), "  b ".into(), "   ".into()],
        };
        assert_eq!(p.last_line(), Some("b"));
    }
}
