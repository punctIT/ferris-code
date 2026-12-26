use super::*;
use crate::themes::format::mascot::chosen;

fn names(films: &[PathBuf]) -> Vec<String> {
    let name = |film: &PathBuf| film.file_name().unwrap().to_string_lossy().into_owned();
    films.iter().map(name).collect()
}

fn background(theme: &Theme, light: bool) -> Option<String> {
    let picture = theme.background.picture(light)?;
    Some(names(&[picture.to_owned()]).remove(0))
}

#[test]
fn what_lies_in_the_folders_of_a_theme_is_used() {
    let folder = Folder::new("slots");
    for name in [
        "Background/sea.png",
        "Background/Light.png",
        "mascot/Idle/b.png",
        "mascot/idle-2.png",
        "mascot/walking.png",
        "mascot/sleeping/one/deep.png",
    ] {
        folder.picture(name);
    }
    folder.write("Background/notes.txt", "mine");
    folder.write("mascot/Idle/.hidden.png", "no");
    let theme = read("[mascot]\nname = \"Miso\"", Some(&folder)).unwrap();
    assert_eq!(background(&theme, false).unwrap(), "sea.png");
    assert_eq!(background(&theme, true).unwrap(), "Light.png");
    assert_eq!(theme.background.dim, 25);
    let mascot = theme.mascot.clone().unwrap();
    assert_eq!(mascot.name(), "Miso");
    let films = |state| names(mascot.films(state));
    assert_eq!(films(MascotState::Idle), ["idle-2.png", "b.png"]);
    let walking = MascotState::Walking { right: false };
    assert_eq!(films(walking), ["walking.png"]);
    assert_eq!(films(MascotState::Sleeping), films(MascotState::Idle));
    assert!(theme.has_files());
}

#[test]
fn two_files_are_enough_for_a_theme() {
    let folder = Folder::new("two-files");
    folder.picture("background.png");
    folder.picture("mascot.png");
    let theme = read("", Some(&folder)).unwrap();
    assert_eq!(background(&theme, true).unwrap(), "background.png");
    let mascot = theme.mascot.unwrap();
    assert_eq!(mascot.name(), "Buddy");
    assert_eq!(names(mascot.films(MascotState::Held)), ["mascot.png"]);

    let folder = Folder::new("one-mascot");
    folder.picture("mascot/tiny_crab-2.png");
    let mascot = read("", Some(&folder)).unwrap().mascot.unwrap();
    assert_eq!(mascot.name(), "Tiny crab");
}

#[test]
fn a_file_named_in_the_theme_goes_first() {
    let folder = Folder::new("named-first");
    for name in [
        "background/a.png",
        "background/z.png",
        "mascot/idle/a.png",
        "mascot/walking/b.png",
        "cat/sit.png",
    ] {
        folder.picture(name);
    }
    let text = "[background]\nlight_picture = \"background/a.png\"\ndim = 0\n[mascot]\nidle = \"cat/sit.png\"";
    let theme = read(text, Some(&folder)).unwrap();
    assert_eq!(background(&theme, false).unwrap(), "z.png");
    assert_eq!(background(&theme, true).unwrap(), "a.png");
    assert_eq!(theme.background.dim, 0);
    let mascot = theme.mascot.unwrap();
    assert_eq!(names(mascot.films(MascotState::Idle)), ["sit.png"]);
    let walking = MascotState::Walking { right: true };
    assert_eq!(names(mascot.films(walking)), ["b.png"]);
}

#[test]
fn empty_folders_change_nothing() {
    let folder = Folder::new("empty-slots");
    folder.write("mascot/idle/README.md", "put a GIF here");
    folder.write("fonts/text/OFL.txt", "a licence");
    fs::create_dir_all(folder.0.join("background")).unwrap();
    let theme = read(
        "[background]\nscene = \"beach\"\n[mascot]\nname = \"B\"",
        Some(&folder),
    );
    let theme = theme.unwrap();
    assert!(!theme.has_files());
    assert_eq!(theme.background, Background::of_scene(Scene::Beach));
}

#[test]
fn what_can_not_be_used_is_told() {
    let folder = Folder::new("slot-mistakes");
    folder.write("background/sea.mp4", "a video");
    assert!(problem("", Some(&folder)).contains("background/sea.mp4 is a video"));
    let folder = Folder::new("slot-words");
    folder.write("mascot/idle/cat.gif", "words");
    assert!(problem("", Some(&folder)).contains("mascot/idle/cat.gif is not a picture"));
    let folder = Folder::new("slot-font");
    folder.write("fonts/code.ttf", "words");
    assert!(problem("", Some(&folder)).contains("fonts/code.ttf is not a font"));
    let folder = Folder::new("slot-many");
    for n in 0..9 {
        folder.picture(&format!("mascot/idle/{n}.png"));
    }
    assert!(problem("", Some(&folder)).contains("at most 8"));
}

#[test]
fn a_mascot_can_be_one_file_or_a_folder() {
    let folder = Folder::new("Tiny cat");
    let one = folder.0.join("grey-cat.png");
    folder.picture("grey-cat.png");
    let mascot = chosen(&one).unwrap();
    assert_eq!(mascot.name(), "Grey cat");
    assert_eq!(names(mascot.films(MascotState::Working)), ["grey-cat.png"]);

    folder.picture("walking/1.png");
    folder.picture("Sleeping.png");
    let mascot = chosen(&folder.0).unwrap();
    assert!(mascot.name().starts_with("Ferris code themes"));
    let films = |state| names(mascot.films(state));
    assert_eq!(films(MascotState::Idle), ["grey-cat.png"]);
    assert_eq!(films(MascotState::Walking { right: true }), ["1.png"]);
    assert_eq!(films(MascotState::Offline), ["Sleeping.png"]);

    folder.write("words.gif", "words");
    assert!(chosen(&folder.0.join("words.gif")).is_err());
    let empty = Folder::new("no-mascot");
    assert!(chosen(&empty.0).unwrap_err().contains("no GIF"));
}
