use super::*;
use crate::mascot::MascotState;
use crate::themes::{BackgroundChoice, LookChoice, MascotChoice, Scene};

fn make(library: &mut Library, theme: &Theme, choice: &LookChoice) -> String {
    let shelves = library.prepared_folder().unwrap().to_owned();
    let id = starter::write(&shelves, theme, choice).unwrap();
    library.look_again();
    id
}

#[test]
fn a_new_theme_begins_like_the_one_in_use() {
    let data = Folder::new("starter");
    let mut library = Library::open(Some(&data.0));
    let choice = LookChoice::default();
    for theme in built_in::all() {
        let id = make(&mut library, theme, &choice);
        let made = library.find(&id).unwrap();
        assert_eq!(made.name, format!("My {}", theme.name));
        assert_eq!(made.background, theme.background);
        assert_eq!(made.text, theme.text);
        assert_eq!(made.only(), theme.only());
        assert!(made.mascot.is_none());
        let bg = |theme: &Theme| {
            let light = theme.only() == Some(true);
            let colors = if light { &theme.light } else { &theme.dark };
            colors.as_ref().unwrap().palette(light).bg
        };
        assert_eq!(bg(&made), bg(theme));
    }
    let again = make(&mut library, &built_in::usual_theme(), &choice);
    assert_eq!(again, "my-ferris-2");
}

#[test]
fn a_new_theme_is_a_whole_folder_that_waits_for_files() {
    let data = Folder::new("starter-whole");
    let mut library = Library::open(Some(&data.0));
    let ferris = built_in::usual_theme();
    let id = make(&mut library, &ferris, &LookChoice::default());
    let folder = library.folder_of(&id).unwrap().to_owned();
    assert!(folder.join("README.md").is_file() && folder.join("theme.toml").is_file());
    for slot in [
        "background",
        "fonts/text",
        "fonts/strong",
        "fonts/code",
        "mascot/idle",
        "mascot/working",
        "mascot/walking",
        "mascot/announcing",
    ] {
        assert!(folder.join(slot).is_dir(), "{slot}");
    }
    data.picture(&format!("themes/{id}/background/sea.png"));
    data.picture(&format!("themes/{id}/mascot/idle/cat.png"));
    library.look_again();
    let theme = library.find(&id).unwrap();
    let picture = theme.background.picture(false).unwrap();
    assert!(picture.ends_with("background/sea.png"));
    let mascot = theme.mascot.clone().unwrap();
    assert_eq!(mascot.films(MascotState::Done).len(), 1);
}

#[test]
fn what_was_chosen_goes_into_the_new_theme() {
    let data = Folder::new("starter-chosen");
    let from = Folder::new("starter-pictures");
    for name in [
        "light.PNG",
        "Miso/idle.png",
        "Miso/idle/idle.png",
        "Miso/held.png",
    ] {
        from.picture(name);
    }
    let mut library = Library::open(Some(&data.0));
    let choice = LookChoice {
        accent: Some("#3355FF".into()),
        background: BackgroundChoice::Picture,
        picture: Some(from.0.join("light.PNG")),
        mascot: MascotChoice::Own,
        own_mascot: Some(from.0.join("Miso")),
        ..LookChoice::default()
    };
    let id = make(&mut library, &built_in::usual_theme(), &choice);
    drop(from);
    let theme = library.find(&id).unwrap();
    let picture = theme.background.picture(false).unwrap();
    assert!(picture.ends_with("background/background.png"));
    let mascot = theme.mascot.clone().unwrap();
    assert_eq!(mascot.name(), "Miso");
    assert_eq!(mascot.films(MascotState::Idle).len(), 2);
    assert!(mascot.films(MascotState::Held)[0].ends_with("mascot/held/held-1.png"));
    for (colors, light) in [(&theme.dark, false), (&theme.light, true)] {
        let accent = colors.as_ref().unwrap().palette(light).accent;
        assert_eq!(accent, crate::ui::theme::hex(0x3355FF));
    }

    let choice = LookChoice {
        background: BackgroundChoice::Beach,
        mascot: MascotChoice::Ferris,
        ..LookChoice::default()
    };
    let plain = make(&mut library, &theme, &choice);
    let plain = library.find(&plain).unwrap();
    assert_eq!(plain.background.scene, Scene::Beach);
    assert!(plain.background.picture(false).is_none() && plain.mascot.is_none());
    assert!(library.find(&id).unwrap().mascot.is_some());
}

#[test]
fn a_new_theme_from_an_own_one_brings_its_files() {
    let data = Folder::new("starter-own");
    let text = "author = \"A\"\nname = \"Night\"\n[background]\npicture = \"sky.png\"\n";
    data.write("themes/night/theme.toml", text);
    data.picture("themes/night/sky.png");
    data.write("themes/night/README.md", "mine");
    let mut library = Library::open(Some(&data.0));
    let night = library.find("night").unwrap();
    let choice = LookChoice::default();
    let id = make(&mut library, &night, &choice);
    let made = library.find(&id).unwrap();
    assert_eq!((id.as_str(), made.name.as_str()), ("my-night", "My Night"));
    assert_eq!(made.author, "A");
    let folder = library.folder_of(&id).unwrap();
    assert!(folder.join("sky.png").is_file());
    assert!(!folder.join("background").exists() && folder.join("mascot/idle").is_dir());
    let guide = fs::read_to_string(folder.join("README.md")).unwrap();
    assert_eq!(guide, "mine");
    let next = make(&mut library, &made, &choice);
    assert_eq!(library.find(&next).unwrap().name, "My Night");
    assert_eq!(library.find("night").unwrap().name, "Night");
}

#[test]
fn folders_with_large_letters_are_not_doubled() {
    let data = Folder::new("starter-letters");
    data.write("themes/sea/Theme.toml", "\u{feff}name = \"Sea\"");
    data.picture("themes/sea/Background/sea.png");
    data.picture("themes/sea/Mascot/Idle/cat.png");
    let mut library = Library::open(Some(&data.0));
    let sea = library.find("sea").unwrap();
    let id = make(&mut library, &sea, &LookChoice::default());
    let made = library.find(&id).unwrap();
    assert_eq!(made.name, "My Sea");
    assert!(made.background.picture(false).is_some() && made.mascot.is_some());
    let entries = fs::read_dir(library.folder_of(&id).unwrap()).unwrap();
    assert_eq!(entries.count(), 5);
}

#[test]
fn a_folder_with_only_pictures_can_be_added() {
    let data = Folder::new("adding-pictures");
    let from = Folder::new("night-garden");
    from.picture("background.png");
    from.picture("mascot/idle/cat.png");
    let mut library = Library::open(Some(&data.0));
    let shelves = library.prepared_folder().unwrap().to_owned();
    let id = adding::add(&from.0, &shelves).unwrap();
    library.look_again();
    let theme = library.find(&id).unwrap();
    assert!(theme.name.ends_with("night garden"), "{}", theme.name);
    assert!(theme.mascot.is_some() && theme.background.picture(true).is_some());
}
