use std::fs;
use std::path::Path;

use agent::workspace::Boundary;
use common::{DiffLine, DiffLineKind, FileView};

const BIGGEST: u64 = 2 * 1024 * 1024;
const MOST_LINES: usize = 5000;

pub fn read(folder: &str, path: &str) -> Result<FileView, String> {
    let gone = "This file can't be found.";
    let boundary = Boundary::new(Path::new(folder)).map_err(|_| gone)?;
    let place = boundary.locate(path).map_err(|_| gone)?;
    if !place.inside {
        return Err("This file is outside the folder of this session.".into());
    }
    let about = fs::metadata(&place.path).map_err(|_| gone)?;
    if !about.is_file() {
        return Err(gone.into());
    }
    if about.len() > BIGGEST {
        return Err("This file is too big to show.".into());
    }
    let bytes = fs::read(&place.path).map_err(|_| "This file can't be opened.")?;
    if bytes.contains(&0) {
        return Err("This is not a text file.".into());
    }
    let text = String::from_utf8_lossy(&bytes);
    let lines = text.lines().take(MOST_LINES).zip(1..);
    Ok(FileView {
        path: path.to_owned(),
        lang: FileView::lang_of(path),
        lines: lines
            .map(|(line, number)| DiffLine {
                kind: DiffLineKind::Context,
                number,
                text: line.to_owned(),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    #[test]
    fn only_files_of_the_folder_are_shown() {
        let test = TestFolder::new("files");
        test.write("app/src/main.rs", "fn main() {\n}\n");
        test.write("notes.txt", "outside");
        let folder = test.path().join("app").display().to_string();
        let file = read(&folder, "src/main.rs").unwrap();
        assert_eq!((file.lang.as_str(), file.lines.len()), ("rs", 2));
        assert_eq!(file.lines[1].number, 2);
        assert!(
            read(&folder, "../notes.txt")
                .unwrap_err()
                .contains("outside")
        );
        assert!(read(&folder, "src").is_err());
        assert!(read(&folder, "gone.rs").is_err());
    }
}
