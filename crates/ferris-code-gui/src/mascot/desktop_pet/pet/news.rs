use crate::mascot::desktop_pet::pet::{Mode, Pet};
use crate::state::popups::notices::{Notice, Place};

impl Pet {
    pub(super) fn listen(&mut self, now: f64) -> Option<(Notice, usize)> {
        let mut notices = self.notices.lock();
        if notices.place() != Place::Pet {
            return None;
        }
        notices.pass(now, self.hover || self.press.is_some(), self.still);
        let notice = notices.list().first()?.clone();
        Some((notice, notices.list().len() - 1))
    }

    pub(super) fn react(&mut self, news: Option<u32>, now: f64, min_x: f32, max_x: f32) {
        let free = !matches!(self.mode, Mode::Held | Mode::Fall);
        let telling = self.mode == Mode::Tell;
        match news {
            Some(number) if free && !(telling && self.told == Some(number)) => {
                self.told = Some(number);
                self.set(Mode::Tell, now, f32::INFINITY);
            }
            None if telling => self.next(now, min_x, max_x),
            _ => {}
        }
    }
}
