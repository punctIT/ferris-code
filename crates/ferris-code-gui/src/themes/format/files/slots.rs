use std::fs;
use std::path::{Path, PathBuf};

use crate::themes::format::files::{FONTS, Files, PICTURES, has_ending};
use crate::themes::format::naming::called;
use crate::ui::theme::fonts::FontFile;

const VIDEOS: [&str; 7] = ["mp4", "m4v", "mov", "webm", "avi", "mkv", "wmv"];

impl Files<'_> {
    pub(in crate::themes::format) fn pictures_in(
        &self,
        slot: &str,
        except: &[&str],
    ) -> Result<Vec<PathBuf>, String> {
        let mut names = self.names_in(slot);
        names.retain(|name| !except.contains(&called(last(name)).as_str()));
        let is = |name: &String, endings| has_ending(Path::new(name), endings);
        if let Some(video) = names.iter().find(|name| is(name, &VIDEOS)) {
            return Err(format!(
                "{video} is a video. Save it as a GIF or an animated WebP."
            ));
        }
        let pictures = names.iter().filter(|name| is(name, &PICTURES));
        pictures.map(|name| self.picture(name)).collect()
    }

    pub(in crate::themes::format) fn font_in(
        &self,
        slot: &str,
    ) -> Result<Option<FontFile>, String> {
        let names = self.names_in(slot);
        let font = names
            .iter()
            .find(|name| has_ending(Path::new(name), &FONTS));
        font.map(|name| self.font(name)).transpose()
    }

    fn names_in(&self, slot: &str) -> Vec<String> {
        if slot.is_empty() {
            return self.list(slot);
        }
        let (around, own) = slot.rsplit_once('/').unwrap_or(("", slot));
        let mut names = self.list(around);
        names.retain(|name| called(last(name)) == own);
        names.extend(self.list(slot));
        names
    }

    fn list(&self, place: &str) -> Vec<String> {
        let folder = self.reach(place).ok();
        let entries = folder.and_then(|folder| fs::read_dir(folder).ok());
        let files = entries.into_iter().flatten().flatten();
        let files = files.filter(|entry| entry.path().is_file());
        let names = files.map(|entry| entry.file_name().to_string_lossy().into_owned());
        let mut names: Vec<String> = names.filter(|name| !name.starts_with('.')).collect();
        names.sort_by_key(|name| name.to_lowercase());
        if !place.is_empty() {
            for name in &mut names {
                *name = format!("{place}/{name}");
            }
        }
        names
    }
}

fn last(name: &str) -> &str {
    name.rsplit_once('/').map_or(name, |(_, last)| last)
}
