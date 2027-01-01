use std::time::{Duration, Instant};

use appcui::input::KeyCode;

use crate::desk::Action;
use crate::platform::clipboard;
use crate::platform::keys::Stroke;
use crate::stage::composer::{Composer, Outcome, inside};
use crate::text::Step;

const TOO_FAST_FOR_FINGERS: Duration = Duration::from_millis(8);

impl Composer {
    pub fn key(&mut self, key: Stroke) -> Outcome {
        let is_pasted = self.comes_from_a_paste();
        let outcome = if self.list.open && !is_pasted {
            self.key_in_the_list(key)
        } else {
            Outcome::Ignored
        };
        let outcome = match outcome {
            Outcome::Ignored => self.key_in_the_text(key, is_pasted),
            taken => taken,
        };
        self.last_key = Some(Instant::now());
        outcome
    }

    pub fn is_in_a_hurry(&self) -> bool {
        self.last_key.is_some_and(is_fast)
    }

    fn comes_from_a_paste(&self) -> bool {
        !cfg!(test) && self.is_in_a_hurry()
    }

    fn key_in_the_list(&mut self, key: Stroke) -> Outcome {
        let count = self.entries.len();
        match key.code {
            KeyCode::Up if key.is_plain() => self.list.step(false, count),
            KeyCode::Down if key.is_plain() => self.list.step(true, count),
            KeyCode::Escape => self.list.dismiss(),
            KeyCode::Tab if key.is_plain() => return self.pick(false),
            KeyCode::Enter if key.is_plain() => return self.pick(true),
            _ => return Outcome::Ignored,
        }
        Outcome::Taken
    }

    fn key_in_the_text(&mut self, key: Stroke, is_pasted: bool) -> Outcome {
        let width = inside(self.area.width());
        if let Some(step) = Step::of(key) {
            if !self.buffer.go(step, key.shift, width) && !key.shift {
                self.walk_history(step);
            }
            return Outcome::Taken;
        }
        match key.code {
            KeyCode::Enter if !key.is_plain() || is_pasted => self.buffer.write("\n"),
            KeyCode::Enter if self.buffer.text().ends_with('\\') => {
                self.buffer.erase(Step::Left);
                self.buffer.write("\n");
            }
            KeyCode::Enter => return self.send(),
            KeyCode::J if key.ctrl && !key.alt => self.buffer.write("\n"),
            KeyCode::X if key.ctrl && !key.alt => {
                let cut = self.buffer.selected().map(str::to_owned);
                let Some(cut) = cut else {
                    return Outcome::Taken;
                };
                self.buffer.write("");
                return Outcome::Does(Action::Copy(cut));
            }
            KeyCode::V if key.ctrl && !key.alt => self.paste(),
            KeyCode::Insert if key.shift => self.paste(),
            _ => {
                if key.letter.is_some() {
                    self.history.leave();
                }
                if !self.buffer.key(key) {
                    return Outcome::Ignored;
                }
            }
        }
        Outcome::Taken
    }

    fn paste(&mut self) {
        if let Some(text) = clipboard::paste() {
            self.buffer.write(&text);
        }
    }

    fn send(&mut self) -> Outcome {
        if self.buffer.is_empty() {
            return Outcome::Taken;
        }
        let text = self.buffer.take();
        self.history.add(&text);
        self.list.close();
        Outcome::Does(Action::Send(text))
    }

    fn walk_history(&mut self, step: Step) {
        if !self.buffer.is_empty() && !self.history.is_walked() {
            return;
        }
        let text = match step {
            Step::Up => self.history.earlier(self.buffer.text()),
            Step::Down => self.history.later(),
            _ => None,
        };
        if let Some(text) = text {
            self.buffer.set(text);
        }
    }
}

fn is_fast(last: Instant) -> bool {
    last.elapsed() < TOO_FAST_FOR_FINGERS
}
