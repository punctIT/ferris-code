use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Popup};

use common::SessionId;

use crate::app::FerrisCodeApp;
use crate::state::Action;
use crate::ui::text::selection;
use crate::views::side_panels::preview::{line_note_input, side_input};

impl FerrisCodeApp {
    pub(in crate::app) fn shortcuts(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let cmd = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        ctx.input_mut(|i| {
            for (shortcut, action) in [
                (cmd(Key::K), Action::ToggleSearch),
                (cmd(Key::N), Action::NewSession),
                (cmd(Key::B), Action::ToggleSidebar),
                (cmd(Key::Comma), Action::OpenSettings(None)),
                (
                    KeyboardShortcut::new(Modifiers::SHIFT, Key::Tab),
                    Action::CycleMode,
                ),
            ] {
                if i.consume_shortcut(&shortcut) {
                    actions.push(action);
                }
            }
            if i.consume_shortcut(&cmd(Key::Q)) {
                actions.push(Action::Quit);
            }
        });
        if let Some(id) = self.open_view_session()
            && self.state.dialog.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
        {
            actions.push(Action::AskToRename(id));
        }
        let is_written = |(session, path): &(SessionId, String)| {
            ctx.memory(|m| m.has_focus(line_note_input(*session, path)))
        };
        let written = self
            .state
            .preview
            .notes
            .keys()
            .find(|note| is_written(note));
        if let Some((_, path)) = written
            && !Popup::is_any_open(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            actions.push(Action::CloseLineNote(path.clone()));
        }
        if let Some((talk, can_stop)) = self.side_talk_in_use(ctx)
            && !self.state.settings.open
            && !self.state.search.open
            && self.state.dialog.is_none()
            && !Popup::is_any_open(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            if can_stop {
                actions.push(Action::StopAgent(talk));
            } else {
                ctx.memory_mut(|m| m.surrender_focus(side_input(talk)));
            }
        }
        if self.state.preview.whole_window
            && self.preview_shown()
            && !self.state.settings.open
            && !self.state.search.open
            && self.state.dialog.is_none()
            && !Popup::is_any_open(ctx)
            && !ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            actions.push(Action::ToggleWholePanel);
        }
        if self.busy()
            && !self.state.settings.open
            && !self.state.search.open
            && !self.state.composer.suggestions.open
            && self.state.dialog.is_none()
            && !Popup::is_any_open(ctx)
            && !selection::is_held(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            actions.push(Action::Interrupt);
        }
    }
}
