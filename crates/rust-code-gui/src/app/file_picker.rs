use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{Context, ViewportId};
use rfd::FileDialog;

use crate::state::Pick;

const IMAGES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

pub struct Answer {
    pub pick: Pick,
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
        self.open = false;
        Some(answer)
    }
}

fn title(pick: Pick) -> &'static str {
    match pick {
        Pick::Workspace => "Open a folder",
        Pick::Files => "Add files",
        Pick::Images => "Add images",
        Pick::Folder => "Add a folder",
    }
}

fn ask(dialog: FileDialog, pick: Pick) -> Vec<PathBuf> {
    match pick {
        Pick::Workspace | Pick::Folder => dialog.pick_folder().into_iter().collect(),
        Pick::Files => dialog.pick_files().unwrap_or_default(),
        Pick::Images => dialog
            .add_filter("Images", &IMAGES)
            .pick_files()
            .unwrap_or_default(),
    }
}
