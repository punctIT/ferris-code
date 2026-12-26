use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{SystemTime, UNIX_EPOCH};

use common::{PICTURE_ENDINGS, data};
use eframe::egui::{ColorImage, Context, ViewportId};
use image::{ExtendedColorType, ImageReader, ImageResult, save_buffer};
use rfd::FileDialog;

use crate::platform::desktop::file_dialog;
use crate::state::Pick;
use crate::themes::format::PICTURES;

const NO_DIALOG: &str =
    "This system has no window for choosing files. Install xdg-desktop-portal or zenity.";

pub enum Answer {
    Picked(Pick, Vec<PathBuf>),
    Saved,
    Pasted(PathBuf),
    Copied(ColorImage),
    Failed(&'static str),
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
        file_dialog::start(move || {
            let _ = reply.send(match file_dialog::can_open() {
                true => Answer::Picked(pick, ask(dialog, pick)),
                false => Answer::Failed(NO_DIALOG),
            });
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }

    pub fn save(&mut self, ctx: &Context, frame: &eframe::Frame, from: PathBuf, name: &str) {
        if self.open {
            return;
        }
        self.open = true;
        let ending = from.extension().unwrap_or_default().to_string_lossy();
        let dialog = FileDialog::new()
            .set_title("Save the picture")
            .set_parent(frame)
            .add_filter("Picture", &[&*ending])
            .set_file_name(file_name(name, &ending));
        let (reply, ctx) = (self.reply.clone(), ctx.clone());
        file_dialog::start(move || {
            let _ = reply.send(if file_dialog::can_open() {
                match dialog.save_file().map(|to| fs::copy(&from, to)) {
                    Some(Err(_)) => Answer::Failed("The picture can't be saved there."),
                    Some(Ok(_)) | None => Answer::Saved,
                }
            } else {
                Answer::Failed(NO_DIALOG)
            });
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }

    pub fn copy(&self, ctx: &Context, from: PathBuf) {
        let (reply, ctx) = (self.reply.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = reply.send(match read(&from) {
                Ok(picture) => Answer::Copied(picture),
                Err(_) => Answer::Failed("The picture can't be opened."),
            });
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }

    pub fn answer(&mut self) -> Option<Answer> {
        let answer = self.answers.try_recv().ok()?;
        self.open &= matches!(answer, Answer::Pasted(_) | Answer::Copied(_));
        Some(answer)
    }

    pub fn paste(&self, ctx: &Context, image: Arc<ColorImage>) {
        let Some(folder) = data::folder().map(|data| data::pasted_in(&data)) else {
            return;
        };
        let (reply, ctx) = (self.reply.clone(), ctx.clone());
        std::thread::spawn(move || {
            let kept = keep(&folder, &image);
            let _ = reply.send(kept.map_or(
                Answer::Failed("The picture can't be added."),
                Answer::Pasted,
            ));
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }
}

fn file_name(name: &str, ending: &str) -> String {
    let words = name.split(|c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c));
    let words: Vec<&str> = words.map(str::trim).filter(|w| !w.is_empty()).collect();
    let whole = words.join(" ");
    let same = whole.strip_suffix(ending).and_then(|w| w.strip_suffix('.'));
    let name = same.unwrap_or(&whole).trim_end_matches(['.', '…', ' ']);
    let name = if name.is_empty() { "picture" } else { name };
    format!("{name}.{ending}")
}

fn read(path: &Path) -> ImageResult<ColorImage> {
    let picture = ImageReader::open(path)?.with_guessed_format()?.decode()?;
    let picture = picture.into_rgba8();
    let size = [picture.width() as usize, picture.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, picture.as_raw()))
}

fn keep(folder: &Path, image: &ColorImage) -> Option<PathBuf> {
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
        Pick::Theme => "Add the folder of a theme",
        Pick::Background => "Choose a background",
        Pick::Mascot => "Choose the GIF of a mascot",
        Pick::MascotFolder => "Choose the folder of a mascot",
    }
}

fn ask(dialog: FileDialog, pick: Pick) -> Vec<PathBuf> {
    match pick {
        Pick::Workspace | Pick::Folder | Pick::Theme | Pick::MascotFolder => {
            dialog.pick_folder().into_iter().collect()
        }
        Pick::Preview => dialog.pick_file().into_iter().collect(),
        Pick::Files => dialog.pick_files().unwrap_or_default(),
        Pick::Images => dialog
            .add_filter("Images", &PICTURE_ENDINGS)
            .pick_files()
            .unwrap_or_default(),
        Pick::Background | Pick::Mascot => {
            let dialog = dialog.add_filter("Pictures", &PICTURES);
            dialog.pick_file().into_iter().collect()
        }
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
        let path = keep(&folder, &image).unwrap();
        assert_eq!(read(&path).unwrap(), image);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_picture_gets_a_name_that_a_file_can_have() {
        for (name, file) in [
            ("A crab: \"hello/bye\"", "A crab hello bye.png"),
            ("shot.png", "shot.png"),
            ("A very long wish…", "A very long wish.png"),
            ("??", "picture.png"),
        ] {
            assert_eq!(file_name(name, "png"), file);
        }
    }
}
