use std::path::PathBuf;

use common::PageDeed;
use serde::{Deserialize, Serialize};

use crate::platform::web::{Move, News, Place};

pub const ROLE: &str = "--web-page";

#[derive(Debug, Serialize, Deserialize)]
pub struct Beginning {
    pub window: u32,
    pub filling: Filling,
    pub folder: PathBuf,
    pub place: Place,
    pub light: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Filling {
    Site(String),
    Stage(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Order {
    Open(String),
    Tell(String),
    Make(Move),
    Stand(Place),
    Show,
    Hide,
    Act(PageDeed),
    Look {
        most_bytes: u32,
        picture: Option<PathBuf>,
    },
    DoWithoutPicture,
    SaveMemory,
    StandStill,
    FollowTheme {
        light: bool,
    },
    GiveFocusBack,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Report {
    News(News),
    HasContent,
    Focus(bool),
    Heard(bool),
}
