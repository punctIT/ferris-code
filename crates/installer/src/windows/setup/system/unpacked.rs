use std::fs;
use std::path::PathBuf;

use crate::Product;
use crate::windows::package;
use crate::windows::payload;

const NOT_WHOLE: &str = "This file is not complete. Download it again.";

pub struct Unpacked {
    pub product: Product,
    pub package: PathBuf,
    folder: PathBuf,
}

impl Unpacked {
    pub fn new() -> Result<Self, String> {
        let bytes = payload::take().ok_or(NOT_WHOLE)?;
        let mut name = [0; 8];
        getrandom::fill(&mut name).map_err(|e| e.to_string())?;
        let name = u64::from_le_bytes(name);
        let folder = std::env::temp_dir().join(format!("ferris-code-setup-{name:016x}"));
        fs::create_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let mut this = Self {
            product: Product::ferris_code(),
            package: folder.join("package.msi"),
            folder,
        };
        fs::write(&this.package, bytes).map_err(|e| e.to_string())?;
        this.product = package::read(&this.package).map_err(|_| NOT_WHOLE)?;
        Ok(this)
    }
}

impl Drop for Unpacked {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}
