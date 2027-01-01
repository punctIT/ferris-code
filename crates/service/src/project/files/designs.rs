use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use agent::project::workspace::Boundary;
use common::{DESIGNS, DesignInfo, is_design};

use crate::project::files::version;

const MOST: usize = 60;
const PLACES: &str = "board.json";

type Places = BTreeMap<String, [i32; 2]>;

fn folder_of(folder: &str) -> Option<PathBuf> {
    let boundary = Boundary::new(folder.as_ref()).ok()?;
    let place = boundary.locate(DESIGNS).ok().filter(|place| place.inside)?;
    Some(place.path)
}

fn file_of_places(folder: &Path) -> Option<PathBuf> {
    let file = folder.join(PLACES);
    let is_free = match fs::symlink_metadata(&file) {
        Ok(known) => known.is_file(),
        Err(_) => true,
    };
    is_free.then_some(file)
}

fn places(folder: &Path) -> Places {
    let written = file_of_places(folder).and_then(|file| fs::read_to_string(file).ok());
    let known = written.and_then(|written| serde_json::from_str(&written).ok());
    known.unwrap_or_default()
}

pub fn designs(folder: &str) -> Vec<DesignInfo> {
    let Some(folder) = folder_of(folder) else {
        return Vec::new();
    };
    let places = places(&folder);
    let files = fs::read_dir(&folder).into_iter().flatten().flatten();
    let mut found: Vec<_> = files
        .filter_map(|file| {
            let name = file.file_name().to_str()?.to_owned();
            let path = format!("{DESIGNS}/{name}");
            let about = file.metadata().ok().filter(|about| about.is_file())?;
            let info = DesignInfo {
                version: version(&about),
                place: places.get(&name).copied(),
                path,
            };
            is_design(&info.path).then_some((about.created().ok(), info))
        })
        .collect();
    found.sort_by(|(a, one), (b, two)| (a, &one.path).cmp(&(b, &two.path)));
    found.truncate(MOST);
    found.into_iter().map(|(_, info)| info).collect()
}

pub fn place(folder: &str, path: &str, at: [i32; 2]) {
    let Some(folder) = folder_of(folder).filter(|_| is_design(path)) else {
        return;
    };
    let Some(name) = path.strip_prefix(DESIGNS).and_then(|name| name.get(1..)) else {
        return;
    };
    let mut places = places(&folder);
    places.insert(name.to_owned(), at);
    places.retain(|name, _| folder.join(name).is_file());
    if let Ok(written) = serde_json::to_string_pretty(&places)
        && let Some(file) = file_of_places(&folder)
    {
        let _ = fs::write(file, written + "\n");
    }
}

#[cfg(test)]
mod tests {
    use std::thread::sleep;
    use std::time::Duration;

    use agent::fake::TestFolder;

    use super::*;

    #[test]
    fn pages_come_in_the_order_they_were_made_and_stay_where_they_were_put() {
        let test = TestFolder::new("board");
        for name in ["home.html", "cart.html"] {
            test.write(&format!("app/designs/{name}"), "<p>1</p>");
            sleep(Duration::from_millis(30));
        }
        test.write("app/designs/notes.md", "notes");
        test.write("app/designs/old/a.html", "<p>");
        let folder = test.path().join("app").display().to_string();
        let paths = || -> Vec<String> {
            let found = designs(&folder).into_iter();
            found.map(|design| design.path).collect()
        };
        assert_eq!(paths(), ["designs/home.html", "designs/cart.html"]);
        test.write("app/designs/home.html", "<p>2</p>");
        assert_eq!(paths(), ["designs/home.html", "designs/cart.html"]);
        assert!(designs(&test.path().display().to_string()).is_empty());

        place(&folder, "designs/cart.html", [40, -7]);
        place(&folder, "designs/gone.html", [1, 1]);
        place(&folder, "designs/../../x.html", [1, 1]);
        place(&folder, "main.py", [1, 1]);
        let places: Vec<_> = designs(&folder).iter().map(|d| d.place).collect();
        assert_eq!(places, [None, Some([40, -7])]);
        let written = fs::read_to_string(test.path().join("app/designs/board.json")).unwrap();
        assert!(written.contains("cart.html") && !written.contains("gone"));
        test.write("app/designs/board.json", "not one");
        assert_eq!(designs(&folder)[1].place, None);
    }
}
