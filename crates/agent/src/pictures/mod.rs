mod prepare;

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::Picture;
use sha2::{Digest, Sha256};

use crate::pictures::prepare::{Prepared, prepare, prepare_whole};

const BIGGEST_FILE: u64 = 50 * 1024 * 1024;
const SMALL: &str = "-small";
const ENDINGS: [&str; 2] = ["jpg", "png"];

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
        let ready = prepare(bytes).map_err(|why| refused(name, why))?;
        self.store(name, &ready, None)
    }

    pub fn keep_whole(&self, name: &str, bytes: &[u8]) -> Result<Picture, String> {
        let (whole, small) = prepare_whole(bytes).map_err(|why| refused(name, why))?;
        self.store(name, &whole, small.as_ref())
    }

    fn store(
        &self,
        name: &str,
        ready: &Prepared,
        small: Option<&Prepared>,
    ) -> Result<Picture, String> {
        let folder = self.folder.as_ref();
        let folder = folder.ok_or_else(|| refused(name, "there is no place to keep it"))?;
        let mut mark = String::new();
        for byte in &Sha256::digest(&ready.bytes)[..12] {
            let _ = write!(mark, "{byte:02x}");
        }
        let file = format!("{}/{mark}.{}", self.session, ready.ending);
        let small = small.map(|small| {
            let file = format!("{}/{mark}{SMALL}.{}", self.session, small.ending);
            (file, &small.bytes)
        });
        for (file, bytes) in small.into_iter().chain([(file.clone(), &ready.bytes)]) {
            let path = folder.join(file);
            if !path.is_file() {
                fs::create_dir_all(folder.join(&self.session))
                    .and_then(|()| fs::write(&path, bytes))
                    .map_err(|err| refused(name, &err.to_string()))?;
            }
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
        let folder = self.folder.as_ref()?;
        let start = picture.file.rsplit_once('.').map_or("", |(start, _)| start);
        let mut small = ENDINGS
            .map(|ending| format!("{start}{SMALL}.{ending}"))
            .into_iter();
        let small = small.find(|file| folder.join(file).is_file());
        let file = small.as_ref().unwrap_or(&picture.file);
        let path = folder.join(file);
        let kind = if file.ends_with(".png") {
            "image/png"
        } else {
            "image/jpeg"
        };
        let data = STANDARD.encode(fs::read(path).ok()?);
        Some(Seen { kind, data })
    }
}

fn refused(name: &str, why: &str) -> String {
    format!("{name} can't be shown: {why}.")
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
    fn a_model_gets_the_small_one_of_a_big_picture() {
        let folder = TestFolder::new("album-whole");
        let album = Album::new(Some(folder.path().to_owned()), 7);
        let whole = picture(1700, 40);
        let kept = album.keep_whole("beach", &whole).unwrap();
        assert_eq!((kept.width, kept.height), (1700, 40));
        assert_eq!(fs::read(folder.path().join(&kept.file)).unwrap(), whole);
        let seen = STANDARD.decode(album.open(&kept).unwrap().data).unwrap();
        assert_eq!(image::load_from_memory(&seen).unwrap().width(), 1568);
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
