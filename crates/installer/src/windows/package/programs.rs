use std::path::Path;

use crate::Product;
use crate::windows::package::database::Cell;
use crate::windows::package::{ALL, Contents, FOLDER, MENU, both_names, codes, size};
use crate::windows::{EXE, TERMINAL_EXE};

const TERMINAL: &str = "Terminal";
const FOUND_BY_REGISTRY_64_BIT: i32 = 4 + 256;
const CURRENT_USER: i32 = 1;
const SET_AND_TAKE_BACK: &str = "=-Path";
const AFTER_THE_OTHERS: &str = "[~]";

pub(super) struct Program<'a> {
    pub part: &'static str,
    pub key: &'static str,
    pub from: &'a Path,
    exe: &'static str,
    place: i32,
    mark: &'static str,
    entry: String,
    about: &'static str,
}

pub(super) fn all<'a>(product: &Product, contents: &Contents<'a>) -> [Program<'a>; 2] {
    [
        Program {
            part: ALL,
            key: "app",
            from: contents.app,
            exe: EXE,
            place: 1,
            mark: "Folder",
            entry: product.name.clone(),
            about: "A coding agent for the desktop",
        },
        Program {
            part: TERMINAL,
            key: "terminal",
            from: contents.terminal,
            exe: TERMINAL_EXE,
            place: 2,
            mark: TERMINAL,
            entry: format!("{} in the terminal", product.name),
            about: "The same coding agent in a terminal",
        },
    ]
}

pub(super) fn path() -> Vec<Cell> {
    vec![
        "Path".into(),
        SET_AND_TAKE_BACK.into(),
        format!("{AFTER_THE_OTHERS};[{FOLDER}]").into(),
        TERMINAL.into(),
    ]
}

impl Program<'_> {
    pub fn component(&self, product: &Product) -> Vec<Cell> {
        vec![
            self.part.into(),
            codes::lasting_code(&product.upgrade_code, self.part).into(),
            FOLDER.into(),
            FOUND_BY_REGISTRY_64_BIT.into(),
            Cell::Empty,
            self.mark.into(),
        ]
    }

    pub fn mark(&self, product: &Product) -> Vec<Cell> {
        vec![
            self.mark.into(),
            CURRENT_USER.into(),
            format!("Software\\{}", product.name).into(),
            self.mark.into(),
            format!("[{FOLDER}]").into(),
            self.part.into(),
        ]
    }

    pub fn file(&self, product: &Product) -> Result<Vec<Cell>, String> {
        let name = self.exe.trim_end_matches(".exe");
        Ok(vec![
            self.key.into(),
            self.part.into(),
            both_names(name, self.place, ".exe").into(),
            size(self.from)?.into(),
            format!("{}.0", product.version).into(),
            "1033".into(),
            Cell::Empty,
            self.place.into(),
        ])
    }

    pub fn shortcut(&self) -> Vec<Cell> {
        vec![
            self.part.into(),
            MENU.into(),
            both_names(&self.entry, self.place, "").into(),
            self.part.into(),
            format!("[#{}]", self.key).into(),
            Cell::Empty,
            self.about.into(),
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            FOLDER.into(),
        ]
    }
}
