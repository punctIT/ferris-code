mod making;

use std::time::{Duration, SystemTime};

use super::*;
use crate::themes::format::tests::Folder;

const SIMPLE: &str = "name = \"Mine\"\n[dark]\nbg = \"#101020\"";

fn own(library: &Library) -> Vec<(String, Result<String, String>)> {
    let entries = library.entries().skip(built_in::all().len());
    let entries = entries.map(|entry| match entry {
        Entry::Theme(theme) => (theme.id.clone(), Ok(theme.name.clone())),
        Entry::Broken { id, problem } => (id.to_owned(), Err(problem.to_owned())),
    });
    entries.collect()
}

#[test]
fn every_theme_of_the_app_can_be_read() {
    assert_eq!(built_in::all().len(), built_in::written().len());
    for (theme, (id, _)) in built_in::all().iter().zip(built_in::written()) {
        assert_eq!(theme.id, *id);
        assert!(theme.dark.is_some() || theme.light.is_some());
    }
    assert_eq!(built_in::usual_theme().id, built_in::USUAL);
}

#[test]
fn the_usual_theme_names_every_colour() {
    let usual = built_in::usual_theme();
    for colors in [&usual.dark, &usual.light] {
        let names = colors.as_ref().unwrap().names();
        let mut all = crate::ui::theme::Palette::NAMES.to_vec();
        all.sort_unstable();
        assert_eq!(names, all);
    }
}

#[test]
fn themes_put_in_the_folder_appear_and_follow_changes() {
    let data = Folder::new("library");
    let mut library = Library::open(Some(&data.0));
    assert!(own(&library).is_empty());
    data.write("themes/mine/theme.toml", SIMPLE);
    data.write("themes/bad/theme.toml", "name = ");
    data.write("themes/empty/notes.txt", "nothing yet");
    data.write("themes/ferris/theme.toml", SIMPLE);
    data.write("themes/.git/theme.toml", SIMPLE);
    library.keep_fresh(100.0);
    let found = own(&library);
    let ids: Vec<_> = found.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["bad", "empty", "mine"]);
    assert!(found[0].1.as_ref().unwrap_err().contains("line 1"));
    assert!(found[1].1.as_ref().unwrap_err().contains("no theme.toml"));
    assert_eq!(found[2].1.as_deref(), Ok("Mine"));
    assert_eq!(library.find("ferris").unwrap().name, "Ferris");

    let known = library.find("mine").unwrap();
    library.keep_fresh(200.0);
    assert!(Arc::ptr_eq(&known, &library.find("mine").unwrap()));
    data.write("themes/mine/theme.toml", "name = \"Renamed\"");
    let file = fs::File::options()
        .append(true)
        .open(data.0.join("themes/mine/theme.toml"))
        .unwrap();
    file.set_modified(SystemTime::now() + Duration::from_secs(9))
        .unwrap();
    library.keep_fresh(200.5);
    assert_eq!(library.find("mine").unwrap().name, "Mine");
    library.keep_fresh(201.5);
    assert_eq!(library.find("mine").unwrap().name, "Renamed");
}

#[test]
fn a_chosen_folder_is_copied_whole_but_only_what_belongs() {
    let data = Folder::new("adding");
    let from = Folder::new("My Night! theme");
    from.write(
        "theme.toml",
        "name = \"N\"\n[background]\npicture = \"art/sky.png\"",
    );
    from.picture("art/sky.png");
    from.write("run.exe", "no");
    from.write(".hidden/theme.toml", "no");
    let mut library = Library::open(Some(&data.0));
    let shelves = library.prepared_folder().unwrap().to_owned();
    let first = adding::add(&from.0, &shelves).unwrap();
    let second = adding::add(&from.0.join("theme.toml"), &shelves).unwrap();
    assert!(first.ends_with("my-night-theme"), "{first}");
    assert_eq!(second, format!("{first}-2"));
    let place = shelves.join(&first);
    assert!(place.join("art/sky.png").is_file());
    assert!(!place.join("run.exe").exists());
    assert!(!place.join(".hidden").exists());
    assert_eq!(adding::add(&place, &shelves).unwrap(), first);
    library.look_again();
    assert_eq!(own(&library).len(), 2);

    library.remove(&first).unwrap();
    assert!(!place.exists());
    assert!(library.remove(built_in::USUAL).is_err());
    assert_eq!(own(&library).len(), 1);
    assert!(from.0.join("run.exe").exists());
}

#[test]
fn a_folder_without_a_good_theme_is_not_added() {
    let data = Folder::new("refused");
    let from = Folder::new("refused-one");
    let refused = |told: &str| {
        let problem = adding::add(&from.0, &data.0).unwrap_err();
        assert!(problem.contains(told), "{problem}");
        assert_eq!(fs::read_dir(&data.0).unwrap().count(), 0);
    };
    refused("no theme.toml");
    from.write(
        "theme.toml",
        "name = \"N\"\n[background]\npicture = \"sky.png\"",
    );
    refused("sky.png is missing");
    from.write("theme.toml", SIMPLE);
    for n in 0..201 {
        from.write(&format!("{n}.txt"), "");
    }
    refused("at most 200 files");
}
