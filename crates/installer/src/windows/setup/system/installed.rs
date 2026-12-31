use std::path::PathBuf;

use windows_sys::Win32::System::ApplicationInstallationAndServicing::{
    MsiEnumRelatedProductsW, MsiGetProductInfoW,
};

use crate::windows::package::database::read;
use crate::windows::wide_text::wide;
use crate::windows::{EXE, TERMINAL_EXE};
use crate::{Product, Version};

const CODE_LENGTH: usize = 38;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub code: String,
    pub version: Version,
    pub folder: PathBuf,
}

impl Installed {
    pub fn find(product: &Product) -> Option<Self> {
        let all = (0..).map_while(|place| code(&product.upgrade_code, place));
        let all = all.filter_map(|code| {
            Some(Self {
                version: Version::read(&about(&code, "VersionString")?)?,
                folder: about(&code, "InstallLocation")?.into(),
                code,
            })
        });
        all.max_by_key(|installed| installed.version)
    }

    pub fn app(&self) -> PathBuf {
        self.folder.join(EXE)
    }

    pub fn programs(&self) -> [PathBuf; 2] {
        [self.app(), self.folder.join(TERMINAL_EXE)]
    }
}

fn code(upgrade_code: &str, place: u32) -> Option<String> {
    let mut code = [0; CODE_LENGTH + 1];
    let family = wide(upgrade_code);
    let found = unsafe { MsiEnumRelatedProductsW(family.as_ptr(), 0, place, code.as_mut_ptr()) };
    (found == 0).then(|| String::from_utf16_lossy(&code[..CODE_LENGTH]))
}

fn about(code: &str, what: &str) -> Option<String> {
    let (code, what) = (wide(code), wide(what));
    let about =
        |buffer, size| unsafe { MsiGetProductInfoW(code.as_ptr(), what.as_ptr(), buffer, size) };
    read(about).ok().filter(|text| !text.is_empty())
}
