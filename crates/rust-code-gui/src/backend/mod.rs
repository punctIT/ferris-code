//! Legătura GUI-ului cu service-ul.
//!
//! GUI-ul vorbește doar prin [`Backend`]: trimite [`ClientRequest`] și citește [`ServerEvent`].
//! Acum avem doar [`mock::MockBackend`] (date de test, răspunsuri scriptate); când e gata
//! `service`, se adaugă aici un backend real (proces separat, IPC) cu aceeași interfață.

pub mod mock;
mod mock_data;
mod mock_script;

use common::{ClientRequest, ServerEvent};

pub trait Backend {
    /// Trimite o cerere. Nu blochează.
    fn send(&self, request: ClientRequest);

    /// Următorul eveniment, dacă a venit vreunul. Nu blochează.
    fn try_recv(&self) -> Option<ServerEvent>;
}

/// Funcția chemată de backend când are evenimente noi (GUI-ul o folosește ca să se redeseneze).
pub type Waker = Box<dyn Fn() + Send + 'static>;
