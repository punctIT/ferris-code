use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{SystemTime, UNIX_EPOCH};

use common::{PICTURE_ENDINGS, data};
use eframe::egui::{ColorImage, Context, ViewportId};
use image::{ExtendedColorType, save_buffer};
use rfd::FileDialog;

use crate::state::Pick;

pub struct Answer {
    pub pick: Option<Pick>,
    pub paths: Vec<PathBuf>,
}

pub struct FilePicker {
    reply: Sender<Answer>,
    answers: Receiver<Answer>,
    open: bool,
}

impl Default for FilePicker {
    fn default() -> Self {
        let (reply, answers) = channel();
        Self {
            reply,
            answers,
            open: false,
        }
    }
}

impl FilePicker {
    pub fn open(&mut self, ctx: &Context, frame: &eframe::Frame, pick: Pick, folder: &Path) {
        if self.open {
            return;
        }
        self.open = true;
        let mut dialog = FileDialog::new().set_title(title(pick)).set_parent(frame);
        if folder.is_dir() {
            dialog = dialog.set_directory(folder);
        }
        let (reply, ctx) = (self.reply.clone(), ctx.clone());
        let ask = move || {
            let paths = ask(dialog, pick);
            let pick = Some(pick);
            let _ = reply.send(Answer { pick, paths });
            ctx.request_repaint_of(ViewportId::ROOT);
        };
        if cfg!(target_os = "macos") {
            ask();
        } else {
            std::thread::spawn(ask);
        }
    }

    pub fn answer(&mut self) -> Option<Answer> {
        let answer = self.answers.try_recv().ok()?;
        self.open &= answer.pick.is_none();
        Some(answer)
    }

    pub fn paste(&self, ctx: &Context, image: Arc<ColorImage>) {
        let Some(folder) = data::folder().map(|data| data::pasted_in(&data)) else {
            return;
        };
        let (reply, ctx) = (self.reply.clone(), ctx.clone());
        std::thread::spawn(move || {
            let paths = save(&folder, &image).into_iter().collect();
            let _ = reply.send(Answer { pick: None, paths });
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }
}

fn save(folder: &Path, image: &ColorImage) -> Option<PathBuf> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let path = folder.join(format!("pasted-{}.png", now.as_millis()));
    let size = image.resolution().map(u32::try_from);
    let [Ok(width), Ok(height)] = size else {
        return None;
    };
    let colors = image.pixels().iter();
    let bytes: Vec<u8> = colors.flat_map(|c| c.to_srgba_unmultiplied()).collect();
    fs::create_dir_all(folder).ok()?;
    save_buffer(&path, &bytes, width, height, ExtendedColorType::Rgba8).ok()?;
    Some(path)
}

fn title(pick: Pick) -> &'static str {
    match pick {
        Pick::Workspace => "Open a folder",
        Pick::Preview => "Open a file",
        Pick::Files => "Add files",
        Pick::Images => "Add images",
        Pick::Folder => "Add a folder",
    }
}

fn ask(dialog: FileDialog, pick: Pick) -> Vec<PathBuf> {
    match pick {
        Pick::Workspace | Pick::Folder => dialog.pick_folder().into_iter().collect(),
        Pick::Preview => dialog.pick_file().into_iter().collect(),
        Pick::Files => dialog.pick_files().unwrap_or_default(),
        Pick::Images => dialog
            .add_filter("Images", &PICTURE_ENDINGS)
            .pick_files()
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Color32;

    use super::*;

    #[test]
    fn a_pasted_picture_is_saved_as_it_was() {
        let name = format!("ferris-code-pasted-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let image = ColorImage::filled([3, 2], Color32::from_rgb(200, 90, 10));
        let path = save(&folder, &image).unwrap();
        let read = image::open(&path).unwrap().to_rgb8();
        assert_eq!(read.dimensions(), (3, 2));
        assert_eq!(read.get_pixel(2, 1).0, [200, 90, 10]);
        fs::remove_dir_all(folder).unwrap();
    }
}
