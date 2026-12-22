use serde::{Deserialize, Serialize};

const START: u64 = 0xcbf2_9ce4_8422_2325;
const STEP: u64 = 0x0100_0000_01b3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    size: u64,
    sum: u64,
}

impl Fingerprint {
    pub fn of(bytes: &[u8]) -> Self {
        let add = |sum: u64, byte: &u8| (sum ^ u64::from(*byte)).wrapping_mul(STEP);
        Self {
            size: bytes.len() as u64,
            sum: bytes.iter().fold(START, add),
        }
    }
}
