mod at_work;
mod block;
mod card;
mod composer;
mod conversation;
mod home;
mod parts;
mod strips;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::time::Duration;

use appcui::prelude::*;

use crate::desk::Shared;
use crate::look::colors;
use crate::platform::keys::Stroke;
use crate::stage::parts::{Answer, Parts};

pub use conversation::rows;

const A_BREATH: Duration = Duration::from_millis(40);

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent, events = TimerEvents, emit = Wish)]
pub struct Scene {
    desk: Shared,
    parts: RefCell<Parts>,
}

impl Scene {
    pub fn new(desk: Shared, layout: Layout) -> Self {
        Self {
            base: ControlBase::new(layout, true),
            desk,
            parts: RefCell::new(Parts::default()),
        }
    }

    pub fn follow(&mut self) {
        let draft = self.desk.write().draft.take();
        if let Some(draft) = draft {
            self.parts.get_mut().give_back(draft);
        }
        if self.parts.get_mut().wants_earlier() {
            self.desk.write().read_earlier();
        }
    }

    pub fn types(&mut self, stroke: Stroke) {
        let answer = self.parts.get_mut().key(stroke, &self.desk.read());
        self.answer(answer);
    }

    fn wakes(&self) {
        let sleeps = {
            let desk = self.desk.read();
            desk.touched.set(desk.now());
            desk.sleeps.replace(false)
        };
        if sleeps {
            self.raise_event(scene::Events::Wish);
        }
    }

    fn answer(&mut self, answer: Answer) -> EventProcessStatus {
        match answer {
            Answer::Ignored => EventProcessStatus::Ignored,
            Answer::Seen => EventProcessStatus::Processed,
            Answer::Later => {
                if let Some(timer) = self.timer()
                    && !timer.is_running()
                {
                    timer.start(A_BREATH);
                }
                EventProcessStatus::Ignored
            }
            Answer::Wishes(actions) => {
                for action in actions {
                    self.desk.wish(action);
                }
                self.raise_event(scene::Events::Wish);
                EventProcessStatus::Processed
            }
        }
    }
}

impl OnPaint for Scene {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let p = colors();
        surface.clear(Character::new(' ', p.text, p.bg, CharFlags::None));
        let desk = self.desk.read();
        let mut parts = self.parts.borrow_mut();
        parts.lay_out(&desk, self.size());
        parts.paint(surface, &desk, self.has_focus());
    }
}

impl OnKeyPressed for Scene {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        self.wakes();
        let key = Stroke::new(key, character);
        let answer = self.parts.get_mut().key(key, &self.desk.read());
        self.answer(answer)
    }
}

impl OnMouseEvent for Scene {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        self.wakes();
        let answer = self.parts.get_mut().mouse(event, &self.desk.read());
        self.answer(answer)
    }
}

impl TimerEvents for Scene {
    fn on_update(&mut self, _: u64) -> EventProcessStatus {
        if self.parts.get_mut().is_in_a_hurry() {
            return EventProcessStatus::Ignored;
        }
        if let Some(timer) = self.timer() {
            timer.pause();
        }
        EventProcessStatus::Processed
    }
}
