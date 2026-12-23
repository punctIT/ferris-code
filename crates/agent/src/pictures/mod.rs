mod prepare;

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::Picture;
use sha2::{Digest, Sha256};

use crate::pictures::prepare::prepare;

const BIGGEST_FILE: u64 = 50 * 1024 * 1024;

#[derive(Debug, Default)]
pub struct Album {
    folder: Option<PathBuf>,
    session: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub kind: &'static str,
    pub data: String,
}

impl Seen {
    pub fn as_address(&self) -> String {
        format!("data:{};base64,{}", self.kind, self.data)
    }
}

impl Album {
    pub fn new(folder: Option<PathBuf>, session: u64) -> Self {
        Self {
            folder,
            session: session.to_string(),
        }
    }

    pub fn keep(&self, name: &str, bytes: &[u8]) -> Result<Picture, String> {
        let refused = |why: &str| format!("{name} can't be shown: {why}.");
        let folder = self.folder.as_ref();
        let folder = folder.ok_or_else(|| refused("there is no place to keep it"))?;
        let ready = prepare(bytes).map_err(refused)?;
        let mut mark = String::new();
        for byte in &Sha256::digest(&ready.bytes)[..12] {
            let _ = write!(mark, "{byte:02x}");
        }
        let file = format!("{}/{mark}.{}", self.session, ready.ending);
        let path = folder.join(&file);
        if !path.is_file() {
            fs::create_dir_all(folder.join(&self.session))
                .and_then(|()| fs::write(&path, &ready.bytes))
                .map_err(|err| refused(&err.to_string()))?;
        }
        Ok(Picture {
            file,
            name: name.to_owned(),
            width: ready.width,
            height: ready.height,
        })
    }

    pub fn keep_file(&self, path: &Path) -> Result<Picture, String> {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let name = name.to_string_lossy();
        let about = fs::metadata(path).map_err(|_| format!("{name} doesn't exist."))?;
        if about.len() > BIGGEST_FILE {
            return Err(format!("{name} is too big to be shown."));
        }
        let bytes = fs::read(path).map_err(|err| format!("{name} can't be read: {err}."))?;
        self.keep(&name, &bytes)
    }

    pub fn open(&self, picture: &Picture) -> Option<Seen> {
        let path = self.folder.as_ref()?.join(&picture.file);
        let kind = if picture.file.ends_with(".png") {
            "image/png"
        } else {
            "image/jpeg"
        };
        let data = STANDARD.encode(fs::read(path).ok()?);
        Some(Seen { kind, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{TestFolder, picture};

    #[test]
    fn a_picture_is_kept_once_and_opened_again() {
        let folder = TestFolder::new("album");
        let album = Album::new(Some(folder.path().to_owned()), 7);
        let kept = album.keep("shot.png", &picture(30, 20)).unwrap();
        assert_eq!(
            (kept.name.as_str(), kept.width, kept.height),
            ("shot.png", 30, 20)
        );
        assert!(kept.file.starts_with("7/") && kept.file.ends_with(".png"));
        let same = album.keep("again.png", &picture(30, 20)).unwrap();
        assert_eq!(same.file, kept.file);
        let seen = album.open(&kept).unwrap();
        assert_eq!(seen.kind, "image/png");
        assert_eq!(STANDARD.decode(&seen.data).unwrap(), picture(30, 20));
        assert!(seen.as_address().starts_with("data:image/png;base64,iVBOR"));

        fs::remove_dir_all(folder.path().join("7")).unwrap();
        assert_eq!(album.open(&kept), None);
    }

    #[test]
    fn what_is_not_a_picture_is_explained() {
        let folder = TestFolder::new("album-refused");
        folder.write("notes.png", "hello");
        let album = Album::new(Some(folder.path().join("pictures")), 1);
        let why = |name: &str| album.keep_file(&folder.path().join(name)).unwrap_err();
        assert!(why("notes.png").starts_with("notes.png can't be shown: it isn't"));
        assert_eq!(why("gone.png"), "gone.png doesn't exist.");
        assert!(!folder.path().join("pictures").exists());
        assert!(Album::default().keep("a.png", &picture(1, 1)).is_err());
    }
}
