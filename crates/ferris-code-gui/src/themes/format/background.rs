use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::themes::format::files::Files;

pub const MOST_BLUR: u32 = 40;
const MOST_DIM: u32 = 95;
const USUAL_DIM: u32 = 25;

pub(in crate::themes) const PART: &str = "background";
const LIGHT: &str = "light";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scene {
    Beach,
    #[default]
    Lights,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Background {
    pub scene: Scene,
    pub picture: Option<PathBuf>,
    pub light_picture: Option<PathBuf>,
    pub dim: u32,
    pub blur: u32,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Written {
    #[serde(default)]
    scene: Scene,
    picture: Option<String>,
    light_picture: Option<String>,
    dim: Option<u32>,
    #[serde(default)]
    blur: u32,
}

impl Scene {
    pub(in crate::themes) fn name(self) -> &'static str {
        match self {
            Self::Beach => "beach",
            Self::Lights => "lights",
            Self::None => "none",
        }
    }
}

impl Background {
    pub(super) fn read(written: Written, files: &Files<'_>) -> Result<Self, String> {
        let picture = |name: Option<String>| name.map(|name| files.picture(&name)).transpose();
        let mut light_picture = picture(written.light_picture)?;
        if light_picture.is_none() {
            let found = files.pictures_in(&format!("{PART}/{LIGHT}"), &[])?;
            light_picture = found.into_iter().next();
        }
        let mut picture = picture(written.picture)?;
        if picture.is_none() {
            let mut found = files.pictures_in(PART, &[LIGHT])?.into_iter();
            picture = found.find(|found| Some(found) != light_picture.as_ref());
        }
        let has_picture = picture.is_some() || light_picture.is_some();
        let dim = written
            .dim
            .unwrap_or(if has_picture { USUAL_DIM } else { 0 });
        for (value, most, name) in [(dim, MOST_DIM, "dim"), (written.blur, MOST_BLUR, "blur")] {
            if value > most {
                return Err(format!("[background] {name} has to be at most {most}."));
            }
        }
        Ok(Self {
            scene: written.scene,
            picture,
            light_picture,
            dim,
            blur: written.blur,
        })
    }

    pub fn of_scene(scene: Scene) -> Self {
        Self {
            scene,
            ..Self::default()
        }
    }

    pub fn of_picture(picture: PathBuf) -> Self {
        Self {
            picture: Some(picture),
            dim: USUAL_DIM,
            ..Self::default()
        }
    }

    pub fn picture(&self, light: bool) -> Option<&Path> {
        let of_the_day = self.light_picture.as_ref().filter(|_| light);
        of_the_day.or(self.picture.as_ref()).map(PathBuf::as_path)
    }
}
