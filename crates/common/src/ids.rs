//! Identificatori simpli, ca să nu amestecăm id-urile între ele.

use serde::{Deserialize, Serialize};

/// Id-ul unei sesiuni (code sau chat).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SessionId(pub u64);

/// Id-ul unui mesaj, unic în cadrul unei sesiuni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MessageId(pub u64);
