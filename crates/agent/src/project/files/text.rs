use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::project::files::Fingerprint;

const BIGGEST: u64 = 2 * 1024 * 1024;
const MARK: char = '\u{feff}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFile {
    pub text: String,
    pub fingerprint: Fingerprint,
    marked: bool,
    windows_lines: bool,
}

impl TextFile {
    pub fn read(path: &Path) -> Result<Option<Self>, String> {
        let about = match fs::metadata(path) {
            Ok(about) => about,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("This file can't be opened: {err}.")),
        };
        if about.is_dir() {
            return Err("This is a folder.".into());
        }
        if !about.is_file() || about.len() > BIGGEST {
            return Err("This file is too big to change.".into());
        }
        let bytes = fs::read(path).map_err(|err| format!("This file can't be read: {err}."))?;
        Self::new(bytes).map(Some)
    }

    fn new(bytes: Vec<u8>) -> Result<Self, String> {
        let fingerprint = Fingerprint::of(&bytes);
        let text = String::from_utf8(bytes)
            .ok()
            .filter(|text| !text.contains('\0'))
            .ok_or("This is not a text file, so it can't be changed.")?;
        let (marked, text) = match text.strip_prefix(MARK) {
            Some(rest) => (true, rest.to_owned()),
            None => (false, text),
        };
        let ends = text.matches('\n').count();
        let windows_lines = ends > 0 && text.matches("\r\n").count() == ends;
        Ok(Self {
            text: if windows_lines { simple(&text) } else { text },
            fingerprint,
            marked,
            windows_lines,
        })
    }

    pub fn as_written_here(&self, text: &str) -> String {
        if self.windows_lines {
            simple(text)
        } else {
            text.to_owned()
        }
    }

    pub fn bytes_with(&self, text: &str) -> Vec<u8> {
        let mut content = String::new();
        if self.marked {
            content.push(MARK);
        }
        if self.windows_lines {
            content += &simple(text).replace('\n', "\r\n");
        } else {
            content += text;
        }
        content.into_bytes()
    }
}

fn simple(text: &str) -> String {
    text.replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
        let file = TextFile::new(bytes.to_vec()).unwrap();
        let (from, to) = (file.as_written_here(from), file.as_written_here(to));
        assert!(file.text.contains(&from));
        file.bytes_with(&file.text.replace(&from, &to))
    }

    #[test]
    fn the_file_keeps_its_line_endings_and_its_mark() {
        let windows = "\u{feff}one\r\ntwo\r\n".as_bytes();
        let expected = "\u{feff}one\r\nzwei\r\ndrei\r\n".as_bytes();
        assert_eq!(changed(windows, "two\n", "zwei\ndrei\n"), expected);
        assert_eq!(changed(windows, "two\r\n", "zwei\r\ndrei\n"), expected);
        assert_eq!(changed(b"one\ntwo", "two", "2"), b"one\n2");
        assert_eq!(changed(b"a\r\nb\nc", "b\nc", "d"), b"a\r\nd");
    }

    #[test]
    fn only_text_can_be_changed() {
        assert!(TextFile::new(vec![b'a', 0, b'b']).is_err());
        assert!(TextFile::new(vec![0xff, 0xfe, b'a']).is_err());
    }
}
