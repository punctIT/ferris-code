use eframe::egui::{Rangef, Rect, Ui};

use common::{Message, MessageId, start_of_page};

const SCREENS_KEPT: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Reading {
    pub message: MessageId,
    pub at: Rangef,
}

pub(in crate::views::session::conversation) struct Nearby {
    top: f32,
    from: f32,
    messages: Vec<Rangef>,
}

impl Nearby {
    pub fn new(ui: &Ui, count: usize) -> Self {
        let screen = ui.clip_rect();
        let top = ui.cursor().top();
        Self {
            top,
            from: screen.top() - top - SCREENS_KEPT * screen.height(),
            messages: Vec::with_capacity(count),
        }
    }

    pub fn saw(&mut self, message: Rect) {
        let (top, bottom) = (message.top() - self.top, message.bottom() - self.top);
        self.messages.push(Rangef::new(top, bottom));
    }

    pub(super) fn at(&self, offset: f32, messages: &[Message]) -> Option<Reading> {
        let place = self.messages.iter().position(|at| at.max > offset)?;
        Some(Reading {
            message: messages.get(place)?.id,
            at: self.messages[place],
        })
    }

    pub(super) fn place_of(&self, reading: Reading, messages: &[Message]) -> Option<Rangef> {
        let is_it = |message: &Message| message.id == reading.message;
        let place = messages.iter().position(is_it)?;
        self.messages.get(place).copied()
    }

    pub(super) fn nothing_needed_before(&self, messages: &[Message]) -> Option<MessageId> {
        let first = self.messages.iter().position(|at| at.max >= self.from)?;
        let start = start_of_page(messages.get(..first)?);
        (start > 0).then(|| messages[start].id)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{pos2, vec2};

    use common::Role;

    use super::*;

    #[test]
    fn a_page_above_what_is_near_is_kept() {
        let said = |id: u64| {
            let mut message = Message::user(MessageId(id), "Go on");
            if id.is_multiple_of(2) {
                message.role = Role::Assistant;
            }
            message
        };
        let messages: Vec<_> = (1..=100).map(said).collect();
        let first_kept = |near: usize| {
            let mut nearby = Nearby {
                top: 16.0,
                from: near as f32 * 50.0 + 25.0,
                messages: Vec::new(),
            };
            for place in 0..messages.len() {
                let top = pos2(0.0, 16.0 + place as f32 * 50.0);
                nearby.saw(Rect::from_min_size(top, vec2(700.0, 50.0)));
            }
            nearby.nothing_needed_before(&messages)
        };
        assert_eq!(first_kept(90), Some(MessageId(51)));
        assert_eq!(first_kept(40), None);
        assert_eq!(first_kept(0), None);
    }
}
