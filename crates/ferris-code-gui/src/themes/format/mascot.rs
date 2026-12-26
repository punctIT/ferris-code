use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::mascot::{MascotState, OwnMascot};
use crate::themes::format::files::{Files, is_picture, side_of};
use crate::themes::format::naming::{called, title};

pub(in crate::themes) const PART: &str = "mascot";
pub(in crate::themes) const NAME: &str = "Buddy";
pub(in crate::themes) const SLOTS: [(&str, MascotState); 10] = [
    ("idle", MascotState::Idle),
    ("thinking", MascotState::Thinking),
    ("working", MascotState::Working),
    ("waiting", MascotState::Waiting),
    ("done", MascotState::Done),
    ("sleeping", MascotState::Sleeping),
    ("walking", MascotState::Walking { right: true }),
    ("held", MascotState::Held),
    ("offline", MascotState::Offline),
    ("announcing", MascotState::Announcing),
];

const LONGEST_NAME: usize = 24;
const MOST_ACTS: usize = 8;
const PIXEL_ART: u32 = 64;

#[derive(Deserialize)]
#[serde(untagged)]
enum Acts {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Written {
    name: Option<String>,
    pixelated: Option<bool>,
    idle: Option<Acts>,
    thinking: Option<Acts>,
    working: Option<Acts>,
    waiting: Option<Acts>,
    done: Option<Acts>,
    sleeping: Option<Acts>,
    walking: Option<Acts>,
    held: Option<Acts>,
    offline: Option<Acts>,
    announcing: Option<Acts>,
}

type Films = Vec<PathBuf>;

pub(super) fn read(written: Written, files: &Files<'_>) -> Result<Option<OwnMascot>, String> {
    let name = written.name.as_deref().map(str::trim);
    if name.is_some_and(|name| name.is_empty() || name.chars().count() > LONGEST_NAME) {
        return Err(format!(
            "[mascot] needs a name of at most {LONGEST_NAME} letters."
        ));
    }
    let named = [
        written.idle,
        written.thinking,
        written.working,
        written.waiting,
        written.done,
        written.sleeping,
        written.walking,
        written.held,
        written.offline,
        written.announcing,
    ];
    let mut films: [Films; SLOTS.len()] = Default::default();
    for (((slot, _), acts), films) in SLOTS.iter().zip(named).zip(&mut films) {
        let names = match acts {
            Some(Acts::One(name)) => vec![name],
            Some(Acts::Many(names)) => names,
            None => {
                *films = files.pictures_in(&format!("{PART}/{slot}"), &[])?;
                continue;
            }
        };
        let found = names.iter().map(|name| files.picture(name));
        *films = found.collect::<Result<_, _>>()?;
    }
    gathered(films, name, written.pixelated, || {
        files.pictures_in(PART, &states())
    })
}

pub fn chosen(path: &Path) -> Result<OwnMascot, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if !path.is_dir() {
        let mut films: [Films; SLOTS.len()] = Default::default();
        films[0].extend(is_picture(path).then(|| path.to_owned()));
        let mascot = gathered(films, Some(&named_like(&name)), None, || Ok(vec![]))?;
        return mascot.ok_or_else(|| "This picture can't be opened.".into());
    }
    let files = Files::new(Some(path));
    let mut films: [Films; SLOTS.len()] = Default::default();
    for ((slot, _), films) in SLOTS.iter().zip(&mut films) {
        *films = files.pictures_in(slot, &[])?;
    }
    let name = title(&name, LONGEST_NAME);
    let mascot = gathered(films, name.as_deref(), None, || {
        files.pictures_in("", &states())
    })?;
    mascot.ok_or_else(|| "There is no GIF or picture in this folder.".into())
}

fn gathered(
    mut films: [Films; SLOTS.len()],
    name: Option<&str>,
    pixelated: Option<bool>,
    others: impl FnOnce() -> Result<Films, String>,
) -> Result<Option<OwnMascot>, String> {
    let mut usual = NAME.to_owned();
    if films[0].is_empty() {
        films[0] = others()?;
        if let Some(film) = films[0].first() {
            usual = named_like(&film.file_name().unwrap_or_default().to_string_lossy());
        }
    }
    if films.iter().any(|films| films.len() > MOST_ACTS) {
        return Err(format!(
            "[mascot] can take turns between at most {MOST_ACTS} files."
        ));
    }
    if films[0].is_empty() {
        let any = films.iter().find(|films| !films.is_empty());
        films[0] = any.cloned().unwrap_or_default();
    }
    let Some(first) = films[0].first() else {
        return Ok(None);
    };
    let is_small = || side_of(first).is_some_and(|side| side <= PIXEL_ART);
    let pixelated = pixelated.unwrap_or_else(is_small);
    let mut mascot = OwnMascot::new(name.unwrap_or(&usual), pixelated);
    for ((_, state), films) in SLOTS.into_iter().zip(films) {
        mascot.plays(state, films);
    }
    Ok(Some(mascot))
}

fn states() -> [&'static str; SLOTS.len()] {
    SLOTS.map(|(slot, _)| slot)
}

fn named_like(file: &str) -> String {
    let name = called(file);
    let is_plain = name == PART || states().contains(&name.as_str());
    let name = title(&name, LONGEST_NAME).filter(|_| !is_plain);
    name.unwrap_or_else(|| NAME.to_owned())
}
