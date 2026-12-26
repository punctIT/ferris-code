mod wardrobe;

use std::path::PathBuf;

use eframe::egui::Context;

use crate::app::FerrisCodeApp;
pub(super) use crate::app::appearance::wardrobe::Wardrobe;
use crate::state::LookPart;
use crate::themes::library::{adding, built_in, starter};
use crate::themes::{BackgroundChoice, MascotChoice, format};

impl FerrisCodeApp {
    pub(super) fn follow_look(&mut self, ctx: &Context) {
        if let Some(folder) = self.wardrobe.follow(ctx, &mut self.state) {
            self.show_folder(&folder);
        }
    }

    pub(super) fn add_theme(&mut self, ctx: &Context, chosen: PathBuf) {
        let add = move |shelves: PathBuf| adding::add(&chosen, &shelves);
        self.wardrobe.make(ctx, &mut self.state, false, add);
    }

    pub(super) fn start_own_theme(&mut self, ctx: &Context) {
        let choice = self.state.prefs.look.clone();
        let theme = self.state.appearance.library.find(&choice.theme);
        let theme = theme.unwrap_or_else(built_in::usual_theme);
        let start = move |shelves: PathBuf| starter::write(&shelves, &theme, &choice);
        self.wardrobe.make(ctx, &mut self.state, true, start);
    }

    pub(super) fn remove_theme(&mut self, id: &str) {
        let appearance = &mut self.state.appearance;
        let removed = appearance.library.remove(id);
        let is_gone = removed.is_ok();
        appearance.tell(LookPart::Theme, removed.err());
        if is_gone && self.state.prefs.look.theme == id {
            self.state.prefs.look.wear(built_in::USUAL.into());
        }
    }

    pub(super) fn use_background(&mut self, picture: PathBuf) {
        let is_good = format::is_picture(&picture);
        let problem = (!is_good).then(|| "This picture can't be opened.".to_owned());
        self.state.appearance.tell(LookPart::Background, problem);
        if is_good {
            self.state.prefs.look.picture = Some(picture);
            self.state.prefs.look.background = BackgroundChoice::Picture;
            self.wardrobe.look_again();
        }
    }

    pub(super) fn use_mascot(&mut self, chosen: PathBuf) {
        let problem = format::mascot::chosen(&chosen).err();
        let is_good = problem.is_none();
        self.state.appearance.tell(LookPart::Mascot, problem);
        if is_good {
            self.state.prefs.look.own_mascot = Some(chosen);
            self.state.prefs.look.mascot = MascotChoice::Own;
            self.wardrobe.look_again();
        }
    }
}
