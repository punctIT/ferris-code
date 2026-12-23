mod package;
mod text;
mod word;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use common::Piece;

pub use text::as_text;

const BIGGEST: u64 = 50 * 1024 * 1024;

pub fn read_word(path: &Path) -> Result<Vec<Piece>, String> {
    let file = File::open(path).map_err(|_| "This file can't be opened.")?;
    let mut bytes = Vec::new();
    file.take(BIGGEST + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "This file can't be opened.")?;
    if bytes.len() as u64 > BIGGEST {
        return Err("This document is too big to show.".into());
    }
    word::read(&bytes).ok_or_else(|| "This Word document can't be read.".into())
}
