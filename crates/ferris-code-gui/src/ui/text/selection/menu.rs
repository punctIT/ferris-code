use eframe::egui::{Context, Event, OutputCommand, PointerButton, Pos2, Rect, Ui};

use crate::ui::text::selection::{Selection, with};

#[derive(Debug, Clone, PartialEq)]
pub struct CopyMenu {
    pub at: Pos2,
    pub is_new: bool,
    pub selected: Option<String>,
    pub offers: Vec<(&'static str, String)>,
}

impl Selection {
    pub(super) fn take_right_clicks(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        let mut asked = None;
        events.retain(|event| match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                ..
            } if self.zone_at(ctx, *pos).is_some() => {
                if *pressed {
                    asked = Some(*pos);
                }
                false
            }
            _ => true,
        });
        if asked.is_some() {
            self.asked = asked;
            events.push(Event::Copy);
        }
    }

    pub(super) fn answer_right_click(&mut self, ui: &Ui) {
        if let Some(menu) = &mut self.menu {
            menu.is_new = false;
        }
        let Some(at) = self.asked.take() else {
            return;
        };
        let mut selected = None;
        ui.output_mut(|out| {
            out.commands.retain(|command| match command {
                OutputCommand::CopyText(words) => {
                    selected = Some(words.clone());
                    false
                }
                _ => true,
            });
        });
        self.menu = Some(CopyMenu {
            at,
            is_new: true,
            selected: selected.filter(|_| self.has_words),
            offers: Vec::new(),
        });
        ui.ctx().request_repaint();
    }
}

pub fn offer(ui: &Ui, area: Rect, what: &'static str, text: impl FnOnce() -> String) {
    let clip = ui.clip_rect();
    with(ui.ctx(), |selection| {
        let asks =
            |menu: &&mut CopyMenu| menu.is_new && area.contains(menu.at) && clip.contains(menu.at);
        if let Some(menu) = selection.menu.as_mut().filter(asks) {
            menu.offers.push((what, text()));
        }
    });
}

pub fn menu(ctx: &Context) -> Option<CopyMenu> {
    with(ctx, |selection| selection.menu.clone())
}

pub fn close_menu(ctx: &Context) {
    with(ctx, |selection| selection.menu = None);
}
