use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Write;
use std::mem;
use std::path::{Path, PathBuf};

use agent::permission::{ALLOWED_FILE, FERRIS_FOLDER};
use agent::project::commands::Reach;
use serde::{Deserialize, Serialize};

use crate::consent::allowed::Kind;
use crate::storage::SavedFile;

const NOT_FOR_GIT: (&str, &str) = (".gitignore", "*\n");
const MOST_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Lists {
    pub commands: BTreeSet<String>,
    pub locked_commands: BTreeSet<String>,
    pub online_commands: BTreeSet<String>,
    pub sites: BTreeSet<String>,
    pub tools: BTreeSet<String>,
}

pub struct ProjectFile {
    folder: PathBuf,
    file: SavedFile<Lists>,
}

impl Lists {
    pub fn take_commands(&mut self) -> impl Iterator<Item = (Reach, String)> + use<> {
        let with = |reach, commands: &mut BTreeSet<String>| {
            let commands = mem::take(commands).into_iter();
            commands.map(move |command| (reach, command))
        };
        let inside = with(Reach::Project, &mut self.locked_commands);
        let online = with(Reach::Online, &mut self.online_commands);
        let outside = with(Reach::Everything, &mut self.commands);
        inside.chain(online).chain(outside)
    }

    pub fn of(&mut self, kind: Kind) -> &mut BTreeSet<String> {
        match kind {
            Kind::Command => &mut self.commands,
            Kind::LockedCommand => &mut self.locked_commands,
            Kind::OnlineCommand => &mut self.online_commands,
            Kind::Site => &mut self.sites,
            Kind::Tool => &mut self.tools,
        }
    }
}

impl ProjectFile {
    pub fn of(project: &str) -> Option<Self> {
        let folder = Path::new(project).join(FERRIS_FOLDER);
        let file = folder.join(ALLOWED_FILE);
        let fresh = file.with_extension("toml.new");
        let leads_elsewhere = [&folder, &file, &fresh]
            .into_iter()
            .any(|path| is_link(path));
        let is_too_long = fs::metadata(&file).is_ok_and(|about| about.len() > MOST_BYTES);
        (!leads_elsewhere && !is_too_long).then(|| Self {
            file: SavedFile::new(Some(&folder), ALLOWED_FILE),
            folder,
        })
    }

    pub fn read(&self) -> Lists {
        self.file.read()
    }

    pub fn add(&self, kind: Kind, entry: &str) {
        let is_new = !self.folder.exists();
        let mut lists = self.read();
        if lists.of(kind).insert(entry.to_owned()) {
            self.file.write(&lists);
        }
        if is_new {
            self.hide_from_git();
        }
    }

    fn hide_from_git(&self) {
        let (name, text) = NOT_FOR_GIT;
        if let Ok(mut file) = File::create_new(self.folder.join(name)) {
            let _ = file.write_all(text.as_bytes());
        }
    }
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|about| about.is_symlink())
}
