pub mod designs;

use std::fs::{self, Metadata};
use std::path::Path;
use std::time::UNIX_EPOCH;

use agent::project::documents;
use agent::project::workspace::{Boundary, plain};
use common::{FileContent, FileKind, FileView, NoFile};

const BIGGEST_TEXT: u64 = 2 * 1024 * 1024;
const MOST_LINES: usize = 5000;
const MARK: char = '\u{feff}';

fn because(why: &str) -> NoFile {
    NoFile::Because(why.into())
}

pub fn read(folder: &str, path: &str, anywhere: bool) -> Result<FileView, NoFile> {
    let gone = || because("This file can't be found.");
    let boundary = Boundary::new(Path::new(folder)).map_err(|_| gone())?;
    let place = boundary.locate(path).map_err(|_| gone())?;
    if !place.inside && !anywhere {
        return Err(NoFile::Outside);
    }
    let about = fs::metadata(&place.path).map_err(|_| gone())?;
    if !about.is_file() {
        return Err(gone());
    }
    Ok(FileView {
        path: path.to_owned(),
        place: plain(&place.path).display().to_string(),
        version: version(&about),
        content: content(&place.path, path, &about)?,
    })
}

pub fn save_page(folder: &str, path: &str, text: &str, version: u64) -> Result<FileView, NoFile> {
    let now = read(folder, path, false)?;
    let is_page = matches!(now.content, FileContent::Page(_));
    if !is_page || now.version != version {
        return Ok(now);
    }
    if text.len() as u64 > BIGGEST_TEXT {
        return Err(because("This page is too big to be saved."));
    }
    let before = fs::read(&now.place).ok().map(String::from_utf8);
    let Some(Ok(before)) = before else {
        return Err(because(
            "This page isn't written in UTF-8, so it can't be saved.",
        ));
    };
    let mark = before.chars().next().filter(|first| *first == MARK);
    let text: String = mark.into_iter().chain(text.chars()).collect();
    fs::write(&now.place, text).map_err(|_| because("This page can't be saved."))?;
    read(folder, path, false)
}

pub(super) fn version(about: &Metadata) -> u64 {
    let changed = about.modified().ok();
    let since = changed.and_then(|changed| changed.duration_since(UNIX_EPOCH).ok());
    let moment = since.map_or(0, |since| since.as_nanos() as u64);
    moment ^ about.len().rotate_left(32)
}

fn content(place: &Path, path: &str, about: &Metadata) -> Result<FileContent, NoFile> {
    match FileKind::of(path) {
        FileKind::Pdf => Ok(FileContent::Pdf),
        FileKind::Picture => Ok(FileContent::Picture),
        FileKind::Word => documents::read_word(place)
            .map(FileContent::Word)
            .map_err(NoFile::Because),
        kind @ (FileKind::Markdown | FileKind::Page | FileKind::Text) => {
            if about.len() > BIGGEST_TEXT {
                return Err(because("This file is too big to show."));
            }
            let bytes = fs::read(place).map_err(|_| because("This file can't be opened."))?;
            if bytes.contains(&0) {
                return Err(because("This is not a text file."));
            }
            let text = String::from_utf8_lossy(&bytes);
            let text = text.strip_prefix(MARK).unwrap_or(&text);
            if kind == FileKind::Markdown {
                return Ok(FileContent::Markdown(text.to_owned()));
            }
            if kind == FileKind::Page {
                return Ok(FileContent::Page(text.to_owned()));
            }
            Ok(FileContent::Code {
                lang: FileView::lang_of(path),
                lines: text.lines().take(MOST_LINES).map(str::to_owned).collect(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    #[test]
    fn other_folders_are_read_only_when_the_user_says_so() {
        let test = TestFolder::new("files");
        test.write("app/src/main.rs", "fn main() {\n}\n");
        test.write("notes.txt", "outside");
        let folder = test.path().join("app").display().to_string();
        let file = read(&folder, "src/main.rs", false).unwrap();
        let lines = vec!["fn main() {".to_owned(), "}".to_owned()];
        let lang = "rs".to_owned();
        assert_eq!(file.content, FileContent::Code { lang, lines });
        assert!(file.place.ends_with("main.rs") && !file.place.contains('?'));
        let outside = "../notes.txt";
        assert_eq!(read(&folder, outside, false), Err(NoFile::Outside));
        assert!(read(&folder, outside, true).is_ok());
        assert!(read(&folder, "src", false).is_err());
        assert!(read(&folder, "gone.rs", true).is_err());
    }

    #[test]
    fn every_kind_of_file_is_shown_its_own_way() {
        let test = TestFolder::new("file-kinds");
        for (name, text) in [
            ("a.md", "\u{feff}# Hi"),
            ("a.pdf", "%PDF"),
            ("a.PNG", "png"),
            ("a.docx", "not one"),
            ("a.bin", "a\0b"),
        ] {
            test.write(name, text);
        }
        let folder = test.path().display().to_string();
        let shown = |name: &str| read(&folder, name, false).map(|file| file.content);
        assert_eq!(shown("a.md"), Ok(FileContent::Markdown("# Hi".into())));
        assert_eq!(shown("a.pdf"), Ok(FileContent::Pdf));
        assert_eq!(shown("a.PNG"), Ok(FileContent::Picture));
        let why = "This Word document can't be read.";
        assert_eq!(shown("a.docx"), Err(because(why)));
        assert_eq!(shown("a.bin"), Err(because("This is not a text file.")));
        let before = read(&folder, "a.md", false).unwrap().version;
        test.write("a.md", "# Hi there");
        assert_ne!(read(&folder, "a.md", false).unwrap().version, before);
    }

    #[test]
    fn a_page_is_saved_only_over_what_was_seen() {
        let test = TestFolder::new("file-pages");
        test.write("app/designs/home.html", "<p>1</p>");
        test.write("app/designs/notes.md", "notes");
        test.write("app/main.py", "print()");
        test.write("outside.html", "<p>");
        let folder = test.path().join("app").display().to_string();
        let page = "designs/home.html";
        let seen = read(&folder, page, false).unwrap();
        let saved = save_page(&folder, page, "<p>22</p>", seen.version).unwrap();
        assert_eq!(saved.content, FileContent::Page("<p>22</p>".into()));
        let late = save_page(&folder, page, "<p>333</p>", seen.version).unwrap();
        assert_eq!(late, saved);
        test.write("app/marked.html", "\u{feff}<p>\r\n");
        let seen = read(&folder, "marked.html", false).unwrap();
        save_page(&folder, "marked.html", "<b>\r\n", seen.version).unwrap();
        let bytes = |name: &str| fs::read(test.path().join("app").join(name)).unwrap();
        assert_eq!(bytes("marked.html"), "\u{feff}<b>\r\n".as_bytes());
        let old = test.path().join("app/old.html");
        fs::write(&old, b"<p>caf\xe9</p>").unwrap();
        let seen = read(&folder, "old.html", false).unwrap();
        assert!(save_page(&folder, "old.html", "<p>", seen.version).is_err());
        assert_eq!(bytes("old.html"), b"<p>caf\xe9</p>");
        let code = read(&folder, "main.py", false).unwrap();
        assert_eq!(save_page(&folder, "main.py", "", code.version), Ok(code));
        let outside = save_page(&folder, "../outside.html", "", 0);
        assert_eq!(outside, Err(NoFile::Outside));
    }
}
