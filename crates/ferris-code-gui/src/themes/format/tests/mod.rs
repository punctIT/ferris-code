mod slots;

use std::fs;
use std::path::PathBuf;

use image::RgbaImage;

use super::*;
use crate::mascot::MascotState;
use crate::themes::Scene;

pub(in crate::themes) struct Folder(pub(in crate::themes) PathBuf);

impl Folder {
    pub(in crate::themes) fn new(name: &str) -> Self {
        let id = std::process::id();
        let path = std::env::temp_dir().join(format!("ferris-code-themes-{id}-{name}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub(in crate::themes) fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(in crate::themes) fn picture(&self, name: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        RgbaImage::new(4, 2).save(path).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(text: &str, folder: Option<&Folder>) -> Result<Theme, String> {
    Theme::read("sample", text, folder.map(|folder| folder.0.as_path()))
}

fn problem(text: &str, folder: Option<&Folder>) -> String {
    read(text, folder).unwrap_err()
}

#[test]
fn everything_in_a_theme_is_read() {
    let folder = Folder::new("whole");
    for name in [
        "Back/Night Sky.PNG",
        "cat/sit.png",
        "cat/play.png",
        "cat/nap.png",
    ] {
        folder.picture(name);
    }
    let text = r##"
        name = "Night"
        author = "Somebody"
        [dark]
        bg = "#123"
        accent = "#A0b0C0"
        [text]
        size = 110
        [background]
        picture = "back\\night sky.png"
        dim = 30
        blur = 4
        [mascot]
        name = "Miso"
        pixelated = true
        idle = ["cat/sit.png", "./cat/play.png"]
        sleeping = "cat/nap.png"
    "##;
    let theme = read(text, Some(&folder)).unwrap();
    assert_eq!(
        (theme.name.as_str(), theme.author.as_str()),
        ("Night", "Somebody")
    );
    assert_eq!(theme.only(), Some(false));
    assert_eq!(theme.dark.as_ref().unwrap().names(), ["accent", "bg"]);
    assert_eq!((theme.text.size, theme.text.code_size), (110, 100));
    let background = &theme.background;
    assert_eq!((background.dim, background.blur), (30, 4));
    assert_eq!(background.scene, Scene::Lights);
    assert!(background.picture(false).unwrap().is_file());
    assert_eq!(background.picture(true), background.picture(false));
    let mascot = theme.mascot.unwrap();
    assert_eq!(mascot.name(), "Miso");
    assert_eq!(mascot.films(MascotState::Idle).len(), 2);
    assert_eq!(mascot.films(MascotState::Sleeping).len(), 1);
}

#[test]
fn a_theme_needs_nothing_but_can_have_a_name() {
    assert_eq!(read("", None).unwrap().name, "Sample");
    let theme = read("name = \"Plain\"", None).unwrap();
    assert_eq!(theme.only(), None);
    assert_eq!(theme.text, Text::default());
    assert!(theme.mascot.is_none());
}

#[test]
fn a_mistake_is_named_with_its_place() {
    let folder = Folder::new("mistakes");
    folder.picture("idle.png");
    folder.write("words.png", "words");
    folder.write("words.ttf", "words");
    for (text, told) in [
        ("name = \"A\"\nfoo = 1", "line 2"),
        ("name = \"A\"\n[dark\n", "line 2"),
        ("name = \" \"", "needs a name"),
        (
            "name = \"A\"\n[dark]\nsky = \"#fff\"",
            "no colour called sky",
        ),
        ("name = \"A\"\n[light]\nbg = \"red\"", "[light] bg: red"),
        ("name = \"A\"\n[light]\nbg = \"#+12345\"", "is not a colour"),
        ("name = \"A\"\n[text]\nsize = 500", "between 80 and 150"),
        (
            "name = \"A\"\n[text]\nfont = \"no.ttf\"",
            "no.ttf is missing",
        ),
        ("name = \"A\"\n[text]\nfont = \"words.ttf\"", "not a font"),
        (
            "name = \"A\"\n[text]\nfont = \"idle.png\"",
            "one of: ttf, otf",
        ),
        (
            "name = \"A\"\n[background]\npicture = \"words.png\"",
            "not a picture",
        ),
        ("name = \"A\"\n[background]\nscene = \"moon\"", "line 3"),
        ("name = \"A\"\n[background]\nblur = 90", "at most 40"),
        (
            "name = \"A\"\n[mascot]\nname = \"B\"\nidle = \"walk.gif\"",
            "walk.gif is missing",
        ),
        ("name = \"A\"\n[mascot]\nname = \"\"", "needs a name"),
    ] {
        let found = problem(text, Some(&folder));
        assert!(found.contains(told), "{text}: {found}");
    }
}

#[test]
fn a_theme_never_reaches_outside_its_folder() {
    let outer = Folder::new("outer");
    outer.picture("secret.png");
    outer.picture("theme/own.png");
    let inside = Folder(outer.0.join("theme"));
    let absolute = outer.0.join("secret.png").display().to_string();
    for name in [
        "../secret.png",
        "..\\secret.png",
        "a/../../secret.png",
        &absolute,
    ] {
        let text = format!("name = \"A\"\n[background]\npicture = '{name}'");
        let found = problem(&text, Some(&inside));
        assert!(
            found.contains("outside") || found.contains("missing"),
            "{found}"
        );
    }
    let text = "name = \"A\"\n[background]\npicture = \"own.png\"";
    assert!(read(text, Some(&inside)).is_ok());
    assert!(problem(text, None).contains("missing"));
}
