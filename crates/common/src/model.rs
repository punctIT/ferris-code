//! Modele, provideri și modul de permisiuni.

use serde::{Deserialize, Serialize};

/// Cine oferă modelul.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    Anthropic,
    Google,
    /// Modele locale (de ex. Ollama).
    Local,
}

impl ProviderKind {
    /// Numele afișat în meniul de modele.
    pub fn label(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Google => "google",
            Self::Local => "local",
        }
    }
}

/// Un model pe care îl putem folosi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelInfo {
    /// Id-ul folosit de service (de ex. `claude-opus-5-5`).
    pub id: String,
    pub provider: ProviderKind,
    /// Numele lung, de ex. "Claude Opus 5.5".
    pub name: String,
    /// Numele scurt din composer, de ex. "opus-5.5".
    pub short: String,
    /// `false` dacă nu se poate folosi acum (fără cheie, serverul local oprit etc.).
    pub available: bool,
    /// O notă scurtă, de ex. "Not running".
    pub note: Option<String>,
}

/// Cât de liber lucrează agentul într-o sesiune de cod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    /// Cere voie înainte de orice modificare.
    #[default]
    AskBeforeEdits,
    /// Acceptă automat modificările de fișiere.
    AutoAcceptEdits,
    /// Doar plănuiește, nu modifică nimic.
    Plan,
}

impl PermissionMode {
    pub const ALL: [Self; 3] = [Self::AskBeforeEdits, Self::AutoAcceptEdits, Self::Plan];

    pub fn label(self) -> &'static str {
        match self {
            Self::AskBeforeEdits => "ask before edits",
            Self::AutoAcceptEdits => "auto-accept edits",
            Self::Plan => "plan mode",
        }
    }

    /// Următorul mod (butonul din composer le ia la rând).
    pub fn next(self) -> Self {
        match self {
            Self::AskBeforeEdits => Self::AutoAcceptEdits,
            Self::AutoAcceptEdits => Self::Plan,
            Self::Plan => Self::AskBeforeEdits,
        }
    }
}
