pub mod ar;
pub mod tar;

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;

const READ_BY_ALL: u32 = 0o644;
const RUN_BY_ALL: u32 = 0o755;

pub struct Item {
    pub path: String,
    pub mode: u32,
    pub bytes: Vec<u8>,
}

impl Item {
    pub fn file(path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            path: path.into(),
            mode: READ_BY_ALL,
            bytes: bytes.into(),
        }
    }

    pub fn program(path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            mode: RUN_BY_ALL,
            ..Self::file(path, bytes)
        }
    }
}

pub fn squeeze(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut to = GzEncoder::new(Vec::new(), Compression::best());
    to.write_all(bytes).map_err(|e| e.to_string())?;
    to.finish().map_err(|e| e.to_string())
}
