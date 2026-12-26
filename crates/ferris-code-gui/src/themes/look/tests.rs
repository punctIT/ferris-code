use std::path::PathBuf;

use super::*;
use crate::themes::look::choice::FontChoice;
use crate::ui::theme::contrast::{READABLE, contrast};
use crate::ui::theme::fonts::FontFile;
use crate::ui::theme::hex;

fn theme(text: &str) -> Theme {
    Theme::read("sample", text, None).unwrap()
}

fn is_readable(name: &str, c: &Palette) {
    for (ink, on, what) in [
        (c.text, c.bg, "text"),
        (c.text, c.surface, "text on a surface"),
        (c.text_row, c.sidebar, "rows"),
        (c.secondary, c.surface, "secondary"),
        (c.note, c.selected, "notes"),
        (c.muted, c.sidebar, "muted in the sidebar"),
        (c.muted, c.surface, "muted"),
        (c.code_text, c.code_bg, "code"),
        (c.accent_text, c.surface, "accent text"),
        (c.on_accent, c.accent, "text on the accent"),
        (c.inline_code, c.bg, "inline code"),
        (c.green, c.bg, "green"),
        (c.red, c.bg, "red"),
        (c.diff_add_text, c.diff_add_bg, "added"),
        (c.diff_del_text, c.diff_del_bg, "removed"),
        (c.number, c.code_bg, "numbers"),
        (c.function, c.code_bg, "functions"),
    ] {
        let found = contrast(ink, on);
        assert!(found >= READABLE - 0.02, "{name}, {what}: {found:.2}");
    }
}

#[test]
fn every_theme_of_the_app_can_be_read_easily() {
    for theme in built_in::all() {
        let look = Look::of(theme, &LookChoice::default());
        for light in [false, true] {
            let light = look.is_light(light);
            is_readable(&theme.name, look.palette(light));
        }
    }
}

#[test]
fn any_three_colours_make_a_readable_theme() {
    for (bg, text, accent) in [
        (0x000000, 0xFFFFFF, 0x3030FF),
        (0xFFFFFF, 0x000000, 0xFFFF00),
        (0x2B2140, 0xE8DFFF, 0xB26BFF),
        (0xFFE4EC, 0x401020, 0xFF5C8A),
    ] {
        let written = format!(
            "name = \"A\"\n[dark]\nbg = \"#{bg:06X}\"\ntext = \"#{text:06X}\"\naccent = \"#{accent:06X}\""
        );
        let look = Look::of(&theme(&written), &LookChoice::default());
        let palette = look.palette(false);
        assert_eq!((palette.bg, palette.accent), (hex(bg), hex(accent)));
        is_readable(&written, palette);
    }
}

#[test]
fn the_usual_theme_looks_as_it_is_written() {
    let look = Look::of(&built_in::usual_theme(), &LookChoice::default());
    assert_eq!(look, Look::default());
    assert_eq!(look.palette(false).bg, hex(0x141312));
    assert_eq!(look.palette(true).bg, hex(0xFBF8F3));
}

#[test]
fn a_written_colour_is_never_changed() {
    let theme = theme("name = \"A\"\n[light]\nmuted = \"#EEEEEE\"\nborder = \"#F00\"");
    let look = Look::of(&theme, &LookChoice::default());
    assert_eq!(look.palette(true).muted, hex(0xEEEEEE));
    assert_eq!(look.palette(true).border, hex(0xFF0000));
    assert!(look.is_light(false));
}

#[test]
fn own_choices_win_over_the_theme() {
    let theme = theme("name = \"A\"\n[text]\nsize = 110\ncode_size = 90");
    let mut choice = LookChoice::default();
    let look = Look::of(&theme, &choice);
    assert_eq!((look.text.size, look.text.code_size), (110, 90));

    let file = |name: &str| FontFile::at(PathBuf::from(name));
    choice.text_size = Some(900);
    choice.accent = Some("#3355FF".into());
    choice.background = BackgroundChoice::Picture;
    choice.text_font = Some(FontChoice {
        name: "Some".into(),
        text: file("some.ttf"),
        strong: None,
    });
    let look = Look::of(&theme, &choice);
    assert_eq!((look.text.size, look.text.code_size), (150, 90));
    assert_eq!(look.text.fonts.text, Some(file("some.ttf")));
    assert_eq!(look.background, theme.background);
    for light in [false, true] {
        assert_eq!(look.palette(light).accent, hex(0x3355FF));
        is_readable("own accent", look.palette(light));
    }
    choice.picture = Some("sky.png".into());
    let look = Look::of(&theme, &choice);
    assert_eq!(look.background.picture(true), Some("sky.png".as_ref()));

    let text = toml::to_string(&choice).unwrap();
    assert_eq!(toml::from_str::<LookChoice>(&text).unwrap(), choice);
    choice.wear("other".into());
    assert_eq!(choice.accent, None);
    assert_eq!(choice.background, BackgroundChoice::Theme);
    assert_eq!(choice.text_size, Some(900));
}
