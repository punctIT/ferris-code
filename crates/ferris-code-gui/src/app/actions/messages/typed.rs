use eframe::egui::Context;

use crate::app::FerrisCodeApp;
use crate::app::actions::STUDIO;
use crate::state::composer::suggestions::AppCommand;

impl FerrisCodeApp {
    pub(in crate::app::actions) fn send_what_is_typed(&mut self, ctx: &Context) {
        if let Some(words) = self.words_aside() {
            if self.store.online() {
                self.state.composer.text.clear();
            }
            self.start_aside(words);
        } else if let Some(command) = self.typed_command() {
            self.state.composer.text.clear();
            self.run(ctx, command);
        } else {
            self.send();
        }
    }

    pub(in crate::app::actions) fn run(&mut self, ctx: &Context, command: AppCommand) {
        let action = self.action_of(command);
        self.handle(ctx, action.into_iter().collect());
    }

    pub(in crate::app::actions) fn write_for_the_user(&mut self, text: &str) {
        self.leave_whole_panel();
        self.state.composer.write(text);
        if text == STUDIO {
            self.read_prompts();
        }
    }

    pub(in crate::app::actions) fn detach(&mut self, file: usize) {
        let files = &mut self.state.composer.attachments;
        if file < files.len() {
            files.remove(file);
        }
    }
}
