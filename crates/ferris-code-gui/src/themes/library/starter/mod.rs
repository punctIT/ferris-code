mod chosen;
mod page;

use std::fs;
use std::io;
use std::path::Path;

use crate::themes::format::colors::written;
use crate::themes::format::{FILE, LONGEST_NAME, background, mascot, place_of, text};
use crate::themes::library::adding::{checked, copy, free_id};
use crate::themes::library::starter::page::{Page, TOP};
use crate::themes::{LookChoice, Theme};

const GUIDE: &str = include_str!("../../../../../../assets/themes/guide.md");
const GUIDE_FILE: &str = "README.md";
const MAIN: [&str; 3] = ["bg", "text", "accent"];
const MINE: &str = "My ";

pub fn write(shelves: &Path, theme: &Theme, choice: &LookChoice) -> Result<String, String> {
    let name = MINE.to_owned() + theme.name.trim_start_matches(MINE);
    let name: String = name.chars().take(LONGEST_NAME).collect();
    let id = free_id(shelves, &name);
    let place = shelves.join(&id);
    checked(&place, fill(&place, name.trim(), theme, choice))?;
    Ok(id)
}

fn fill(place: &Path, name: &str, theme: &Theme, choice: &LookChoice) -> Result<(), String> {
    let mut page = match &theme.folder {
        Some(folder) => {
            copy(folder, place)?;
            let text = fs::read_to_string(place_of(place, FILE)).unwrap_or_default();
            Page::of(text.trim_start_matches('\u{feff}'))
        }
        None => first_page(theme),
    };
    let trouble = |_: io::Error| "The new theme can't be written.".to_owned();
    fs::create_dir_all(place).map_err(trouble)?;
    page.say(TOP, "name", name);
    chosen::put(&mut page, place, theme, choice)?;
    make_folders(place, &page).map_err(trouble)?;
    fs::write(place_of(place, FILE), page.text()).map_err(trouble)?;
    let guide = place_of(place, GUIDE_FILE);
    if guide.exists() {
        return Ok(());
    }
    fs::write(guide, GUIDE).map_err(trouble)
}

fn make_folders(place: &Path, page: &Page) -> io::Result<()> {
    let mut slots = vec![(background::PART.to_owned(), background::PART, "picture")];
    slots.extend(text::SLOTS.map(|(slot, key)| (slot.to_owned(), text::PART, key)));
    slots.extend(mascot::SLOTS.map(|(state, _)| {
        let slot = format!("{}/{state}", mascot::PART);
        (slot, mascot::PART, state)
    }));
    let unnamed = slots.iter().filter(|(_, part, key)| !page.has(part, key));
    unnamed
        .map(|(slot, ..)| place_of(place, slot))
        .try_for_each(fs::create_dir_all)
}

fn first_page(theme: &Theme) -> Page {
    let mut page = Page::of("");
    page.say(TOP, "name", &theme.name);
    page.say(TOP, "author", "");
    page.say(background::PART, "scene", theme.background.scene.name());
    page.set(text::PART, "size", &theme.text.size.to_string());
    page.set(text::PART, "code_size", &theme.text.code_size.to_string());
    for (part, light) in [("dark", false), ("light", true)] {
        if theme.only() == Some(!light) {
            continue;
        }
        let given = if light { &theme.light } else { &theme.dark };
        let mut palette = given.clone().unwrap_or_default().palette(light);
        for name in MAIN {
            let color = palette.get_mut(name).copied().unwrap_or_default();
            page.say(part, name, &written(color));
        }
    }
    page
}
