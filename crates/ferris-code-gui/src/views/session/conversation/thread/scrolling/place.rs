use eframe::egui::Rangef;

use common::MessageId;

use super::nearby::Reading;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seen {
    pub width: f32,
    pub height: f32,
    pub room: f32,
    pub offset: f32,
    pub first: Option<MessageId>,
    pub question: Option<MessageId>,
    pub reading: Option<Reading>,
}

impl Seen {
    pub fn end(&self) -> f32 {
        (self.height - self.room).max(0.0)
    }

    pub fn is_at_the_end(&self) -> bool {
        self.offset >= self.end() - 1.0
    }

    pub fn goes_to(&self, before: &Self, place: impl Fn(Reading) -> Option<Rangef>) -> Option<f32> {
        let is_wider_or_narrower = self.width != before.width;
        let is_changed = self.first != before.first || is_wider_or_narrower;
        let to = if self.question != before.question {
            self.end()
        } else if is_changed && let Some(reading) = before.reading {
            if is_wider_or_narrower && before.is_at_the_end() {
                self.end()
            } else {
                place(reading).map_or(self.end(), |now| self.back_to(before, reading.at, now))
            }
        } else if self.height != before.height && self.is_at_the_end() {
            self.end()
        } else {
            return None;
        };
        Some(to.clamp(0.0, self.end()))
    }

    fn back_to(&self, before: &Self, then: Rangef, now: Rangef) -> f32 {
        let read = before.offset - then.min;
        let is_the_same_text = self.width == before.width || read <= 0.0;
        let stretched = if is_the_same_text {
            1.0
        } else {
            now.span() / then.span().max(1.0)
        };
        let scrolled = if self.first < before.first {
            self.offset - before.offset
        } else {
            0.0
        };
        now.min + read * stretched + scrolled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(first: u64, height: f32, offset: f32) -> Seen {
        Seen {
            width: 700.0,
            height,
            room: 500.0,
            offset,
            first: Some(MessageId(first)),
            question: Some(MessageId(90)),
            reading: None,
        }
    }

    fn reads(seen: Seen, top: f32, bottom: f32) -> Seen {
        let reading = Reading {
            message: MessageId(60),
            at: Rangef::new(top, bottom),
        };
        Seen {
            reading: Some(reading),
            ..seen
        }
    }

    fn now_at(top: f32, bottom: f32) -> impl Fn(Reading) -> Option<Rangef> {
        move |reading| (reading.message == MessageId(60)).then(|| Rangef::new(top, bottom))
    }

    #[test]
    fn earlier_messages_dont_move_what_is_read() {
        let before = reads(seen(40, 3000.0, 120.0), 100.0, 400.0);
        let now = seen(20, 7000.0, 120.0);
        let place = now_at(4100.0, 4400.0);
        assert_eq!(now.goes_to(&before, &place), Some(4120.0));
        let scrolled = seen(20, 7000.0, 90.0);
        assert_eq!(scrolled.goes_to(&before, &place), Some(4090.0));
        let there = reads(seen(20, 7000.0, 4120.0), 4100.0, 4400.0);
        assert_eq!(there.goes_to(&there, &place), None);
    }

    #[test]
    fn a_shorter_page_opens_where_it_was_read() {
        let read = reads(seen(20, 7000.0, 5000.0), 4900.0, 5300.0);
        let shorter = seen(40, 3000.0, 2500.0);
        assert_eq!(shorter.goes_to(&read, now_at(900.0, 1300.0)), Some(1000.0));
        assert_eq!(shorter.goes_to(&read, |_| None), Some(2500.0));
    }

    #[test]
    fn a_wider_page_stays_at_the_same_words() {
        let narrow = reads(seen(20, 7000.0, 5000.0), 4800.0, 5200.0);
        let wider = |height: f32, offset: f32| Seen {
            width: 900.0,
            ..seen(20, height, offset)
        };
        let place = now_at(3800.0, 4000.0);
        assert_eq!(wider(5000.0, 4500.0).goes_to(&narrow, &place), Some(3900.0));
        let above_it = reads(seen(20, 7000.0, 4790.0), 4800.0, 5200.0);
        assert_eq!(
            wider(5000.0, 4500.0).goes_to(&above_it, &place),
            Some(3790.0)
        );
        let at_the_end = reads(seen(20, 7000.0, 6500.0), 6100.0, 6900.0);
        assert_eq!(
            wider(5000.0, 4100.0).goes_to(&at_the_end, &place),
            Some(4500.0)
        );
    }

    #[test]
    fn only_the_end_and_a_new_question_are_followed() {
        let middle = reads(seen(40, 3000.0, 700.0), 600.0, 900.0);
        let same = now_at(600.0, 900.0);
        assert_eq!(seen(40, 3400.0, 700.0).goes_to(&middle, &same), None);
        let at_the_end = seen(40, 3400.0, 2900.0);
        assert_eq!(at_the_end.goes_to(&middle, &same), Some(2900.0));
        let asked = Seen {
            question: Some(MessageId(95)),
            ..seen(40, 3400.0, 700.0)
        };
        assert_eq!(asked.goes_to(&middle, &same), Some(2900.0));
    }
}
