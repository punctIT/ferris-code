use appcui::input::{KeyCode, MouseEvent, MouseWheelDirection};
use common::client::words::{permission, plan};
use common::{AskAbout, AskReply};

use crate::desk::{Action, Desk};
use crate::platform::clipboard;
use crate::platform::keys::Stroke;
use crate::stage::card::{BEFORE, Card, HINT, inside, wanted};
use crate::stage::composer::Outcome;
use crate::text::Step;

impl Card {
    pub fn key(&mut self, key: Stroke, desk: &Desk) -> Outcome {
        let writes = self.selected == self.options.len();
        let plain = key.is_plain();
        match key.code {
            KeyCode::Up if plain => self.step(false),
            KeyCode::Down | KeyCode::Tab if plain => self.step(true),
            KeyCode::PageUp => self.scroll(-(self.body_height() as i32)),
            KeyCode::PageDown => self.scroll(self.body_height() as i32),
            KeyCode::Enter => return self.confirm(desk),
            _ if writes && key.is_ctrl(KeyCode::V) => {
                if let Some(text) = clipboard::paste() {
                    self.words.write(&text.replace(['\r', '\n'], " "));
                }
            }
            _ if writes => return self.write(key),
            _ => return self.letter(key, desk),
        }
        Outcome::Taken
    }

    fn write(&mut self, key: Stroke) -> Outcome {
        let width = inside(self.width);
        let taken = match Step::of(key) {
            Some(step) => {
                self.words.go(step, key.shift, width);
                true
            }
            None => self.words.key(key),
        };
        if taken {
            Outcome::Taken
        } else {
            Outcome::Ignored
        }
    }

    fn letter(&mut self, key: Stroke, desk: &Desk) -> Outcome {
        let Some(letter) = key.letter else {
            return Outcome::Ignored;
        };
        let place = letter.to_digit(10).and_then(|digit| digit.checked_sub(1));
        let place = place.map(|place| place as usize);
        match place.filter(|place| *place <= self.options.len()) {
            Some(place) => {
                self.selected = place;
                if place < self.options.len() {
                    return self.confirm(desk);
                }
            }
            None => {
                self.selected = self.options.len();
                self.words.key(key);
            }
        }
        Outcome::Taken
    }

    pub fn mouse(&mut self, event: &MouseEvent, desk: &Desk) -> Outcome {
        match event {
            MouseEvent::Pressed(data) => {
                let top = self.first_option_row();
                let place = usize::try_from(data.y - top).ok();
                if let Some(place) = place.filter(|place| *place <= self.options.len()) {
                    self.selected = place;
                    if place < self.options.len() {
                        return self.confirm(desk);
                    }
                    return Outcome::Taken;
                }
                let inside = usize::try_from(data.y - self.area.top() - 1);
                let row = inside.ok().and_then(|y| self.body.get(self.first + y));
                let column = usize::try_from(data.x - self.area.left() - BEFORE).ok();
                let act = row.zip(column).and_then(|(row, x)| row.act_at(x));
                act.map_or(Outcome::Taken, |act| Outcome::Does((**act).clone()))
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.scroll(-3);
                Outcome::Taken
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.scroll(3);
                Outcome::Taken
            }
            _ => Outcome::Ignored,
        }
    }

    pub(super) fn first_option_row(&self) -> i32 {
        self.area.bottom() - 1 - (HINT + self.options.len()) as i32
    }

    fn step(&mut self, forward: bool) {
        let count = self.options.len() + 1;
        let step = if forward { 1 } else { count - 1 };
        self.selected = (self.selected + step) % count;
    }

    fn scroll(&mut self, rows: i32) {
        let first = self.first.saturating_add_signed(rows as isize);
        self.first = first.min(self.last_first());
    }

    fn confirm(&self, desk: &Desk) -> Outcome {
        let (Some(ask), Some(talk)) = (wanted(desk), desk.talk()) else {
            return Outcome::Taken;
        };
        if !self.has_settled(desk) || self.ask != Some(ask.id) {
            return Outcome::Taken;
        }
        let words = self.words.text().trim();
        let place = self.selected;
        let writes = place == self.options.len();
        if writes && words.is_empty() {
            return Outcome::Taken;
        }
        let deny = |words: &str| AskReply::Deny {
            why: Some(words.to_owned()),
        };
        let reply = match &ask.about {
            AskAbout::Question(_) if writes => AskReply::Answer(words.to_owned()),
            AskAbout::Question(_) => AskReply::Answer(self.options[place].clone()),
            _ if writes => deny(words),
            AskAbout::Plan => plan::reply(place),
            AskAbout::Permission(permission) => match place {
                0 => AskReply::AllowOnce,
                1 => permission::longer_yes(permission).1,
                _ => AskReply::Deny { why: None },
            },
        };
        Outcome::Does(Action::Reply {
            session: talk.summary.id,
            ask: ask.id,
            reply,
        })
    }
}
