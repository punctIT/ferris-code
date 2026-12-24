use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const NAME: &str = "app.cab";
const HOW: &str = "\
.OPTION EXPLICIT
.Set CabinetNameTemplate=app.cab
.Set DiskDirectoryTemplate=.
.Set MaxDiskSize=0
.Set Cabinet=on
.Set Compress=on
.Set CompressionType=LZX
.Set CompressionMemory=21
.Set InfFileName=NUL
.Set RptFileName=NUL
";

pub(super) fn pack(files: &[(&str, &Path)], work: &Path) -> Result<PathBuf, String> {
    let folder = work.join("cabinet");
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut list = HOW.to_owned();
    for (key, from) in files {
        fs::copy(from, folder.join(key)).map_err(|e| format!("{}: {e}", from.display()))?;
        list.push_str(&format!("\"{key}\" \"{key}\"\n"));
    }
    fs::write(folder.join("files.ddf"), list).map_err(|e| e.to_string())?;
    let mut makecab = Command::new("makecab.exe");
    makecab
        .args(["/V1", "/F", "files.ddf"])
        .current_dir(&folder);
    let ended = makecab.creation_flags(CREATE_NO_WINDOW).output();
    let ended = ended.map_err(|e| format!("makecab: {e}"))?;
    let cabinet = folder.join(NAME);
    if ended.status.success() && cabinet.is_file() {
        return Ok(cabinet);
    }
    let said = String::from_utf8_lossy(&ended.stdout);
    Err(format!("makecab: {}", said.trim()))
}
