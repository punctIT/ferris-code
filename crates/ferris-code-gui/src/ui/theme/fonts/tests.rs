use std::fs;

use super::installed::families;
use super::*;

#[test]
fn a_file_that_is_no_font_is_refused() {
    let name = format!("ferris-code-font-{}.ttf", std::process::id());
    let path = std::env::temp_dir().join(name);
    fs::write(&path, b"not a font at all").unwrap();
    assert!(load(&FontFile::at(path.clone())).is_none());
    fs::remove_file(&path).unwrap();
    assert!(load(&FontFile::at(path)).is_none());
}

#[test]
fn the_installed_fonts_can_be_used_and_their_files_are_known() {
    let families = families();
    let known = families.iter().take(12);
    for family in known {
        let text = load(&family.text);
        assert!(text.is_some(), "{} at {:?}", family.name, family.text);
        if let Some(strong) = &family.strong {
            assert!(load(strong).is_some(), "{} strong", family.name);
        }
    }
    let mut names: Vec<_> = families.iter().map(|family| &family.name).collect();
    let all = names.len();
    names.dedup();
    assert_eq!(names.len(), all);
}

#[test]
fn text_is_written_with_the_chosen_font() {
    let families = families();
    let Some(family) = families.iter().find(|family| family.kind == Kind::Code) else {
        return;
    };
    let ctx = egui::Context::default();
    let fonts = Fonts {
        text: Some(family.text.clone()),
        strong: family.strong.clone(),
        code: Some(family.text.clone()),
    };
    install(&ctx, &fonts);
    let mut widths = Vec::new();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        for letter in ["i", "m"] {
            let font = egui::FontId::proportional(20.0);
            let color = egui::Color32::WHITE;
            let drawn = ui.painter().layout_no_wrap(letter.into(), font, color);
            widths.push(drawn.size().x);
        }
    });
    output.textures_delta.clear();
    assert!((widths[0] - widths[1]).abs() < 0.1, "{widths:?}");
}
