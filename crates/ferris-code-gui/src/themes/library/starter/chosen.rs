use std::fs;
use std::io;
use std::path::Path;

use crate::mascot::OwnMascot;
use crate::themes::format::colors::OF_THE_ACCENT;
use crate::themes::format::naming::called;
use crate::themes::format::{background, child, mascot};
use crate::themes::library::starter::page::Page;
use crate::themes::{BackgroundChoice, LookChoice, MascotChoice, Scene, Theme};

pub(super) fn put(
    page: &mut Page,
    place: &Path,
    theme: &Theme,
    choice: &LookChoice,
) -> Result<(), String> {
    if let Some(accent) = &choice.accent {
        let parts = match theme.only() {
            Some(false) => &["dark"][..],
            Some(true) => &["light"],
            None => &["dark", "light"],
        };
        for part in parts {
            page.forget(part, &OF_THE_ACCENT[1..]);
            page.say(part, "accent", accent);
        }
    }
    let written = put_background(page, place, choice);
    written.map_err(|_| "The background can't be copied.".to_owned())?;
    match (choice.mascot, &choice.own_mascot) {
        (MascotChoice::Own, Some(own)) => put_mascot(page, place, Some(&mascot::chosen(own)?)),
        (MascotChoice::Ferris, _) => put_mascot(page, place, None),
        (MascotChoice::Theme | MascotChoice::Own, _) => Ok(()),
    }
    .map_err(|_| "The mascot can't be copied.".to_owned())
}

fn put_background(page: &mut Page, place: &Path, choice: &LookChoice) -> io::Result<()> {
    let part = background::PART;
    let scene = match choice.background {
        BackgroundChoice::Beach => Some(Scene::Beach),
        BackgroundChoice::Lights => Some(Scene::Lights),
        BackgroundChoice::Plain => Some(Scene::None),
        BackgroundChoice::Theme | BackgroundChoice::Picture => None,
    };
    let picture = choice.picture.as_deref();
    let picture = picture.filter(|_| choice.background == BackgroundChoice::Picture);
    if scene.is_none() && picture.is_none() {
        return Ok(());
    }
    clear(place, part)?;
    page.forget(part, &["picture", "light_picture", "dim", "blur"]);
    if let Some(scene) = scene {
        page.say(part, "scene", scene.name());
    }
    match picture {
        Some(picture) => copy_as(picture, &place.join(part), part),
        None => Ok(()),
    }
}

fn put_mascot(page: &mut Page, place: &Path, own: Option<&OwnMascot>) -> io::Result<()> {
    let part = mascot::PART;
    clear(place, part)?;
    page.forget_part(part);
    let Some(own) = own else {
        return Ok(());
    };
    page.say(part, "name", own.name());
    for (slot, state) in mascot::SLOTS {
        for (n, film) in own.own_films(state).iter().enumerate() {
            let folder = place.join(part).join(slot);
            copy_as(film, &folder, &format!("{slot}-{}", n + 1))?;
        }
    }
    Ok(())
}

fn copy_as(file: &Path, folder: &Path, name: &str) -> io::Result<()> {
    let ending = file.extension().unwrap_or_default().to_string_lossy();
    fs::create_dir_all(folder)?;
    let to = folder.join(format!("{name}.{}", ending.to_lowercase()));
    fs::copy(file, to).map(|_| ())
}

fn clear(place: &Path, slot: &str) -> io::Result<()> {
    if let Some(folder) = child(place, slot).filter(|folder| folder.is_dir()) {
        fs::remove_dir_all(folder)?;
    }
    for entry in fs::read_dir(place)?.flatten() {
        let is_one = called(&entry.file_name().to_string_lossy()) == slot;
        if is_one && entry.path().is_file() {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
