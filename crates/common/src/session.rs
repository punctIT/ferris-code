//! Sesiuni: lista din sidebar, detaliile din panoul din dreapta și ce face agentul acum.

use serde::{Deserialize, Serialize};

use crate::{Process, SessionId};

/// Cele două feluri de sesiuni (cele două butoane din sidebar).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SessionKind {
    /// Lucrează într-un folder: citește, scrie, rulează comenzi.
    #[default]
    Code,
    /// Doar conversație.
    Chat,
}

/// Folderul și branch-ul în care lucrează o sesiune de cod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    /// Calea folderului (afișată scurt, de ex. `rust-code/`).
    pub folder: String,
    pub branch: Option<String>,
}

impl Workspace {
    /// Numele scurt al folderului, cu `/` la final.
    pub fn short_name(&self) -> String {
        let name = self
            .folder
            .trim_end_matches(['/', '\\'])
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&self.folder);
        format!("{name}/")
    }
}

/// Ce face agentul într-o sesiune. Mascota din GUI urmează starea asta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Activity {
    #[default]
    Idle,
    Thinking,
    Working,
    /// Așteaptă un răspuns de la utilizator (punctul galben din sidebar).
    NeedsInput,
    Done,
}

/// O sesiune, așa cum apare în sidebar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: SessionId,
    pub kind: SessionKind,
    pub title: String,
    pub pinned: bool,
    pub activity: Activity,
    pub workspace: Option<Workspace>,
}

impl SessionSummary {
    /// Titlul grupului din sidebar: `pinned`, numele folderului sau `recents`.
    pub fn group_label(&self) -> String {
        if self.pinned {
            "pinned".to_owned()
        } else if let Some(ws) = &self.workspace {
            ws.short_name()
        } else {
            "recents".to_owned()
        }
    }
}

/// Un fișier modificat în sesiune.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

/// Ce arată panoul din dreapta.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SessionDetails {
    /// Unde rulează, de ex. `local`.
    pub environment: String,
    pub providers_connected: u32,
    /// Cât din fereastra de context e folosită, 0..=1.
    pub context_used: f32,
    pub changes: Vec<FileChange>,
    /// Comenzile pornite în fundal (cele care rulează și cele terminate de curând).
    pub processes: Vec<Process>,
}
