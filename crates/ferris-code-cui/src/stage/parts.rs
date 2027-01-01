use appcui::graphics::{Color, Rect, Size, Surface};
use appcui::input::{KeyCode, MouseEvent, MouseEventData, MouseWheelDirection};
use common::PermissionMode;

use crate::desk::{Action, Desk, Dialog};
use crate::look::colors;
use crate::platform::keys::Stroke;
use crate::stage::at_work::{self, AtWork};
use crate::stage::block;
use crate::stage::card::Card;
use crate::stage::composer::{Composer, Outcome};
use crate::stage::conversation::{Conversation, Scroll};
use crate::stage::home::Home;
use crate::stage::strips::Strips;

const WHEEL: i32 = 3;
const TWICE: f64 = 2.0;
const AIRY: u32 = 26;

#[derive(Debug, PartialEq)]
pub enum Answer {
    Ignored,
    Seen,
    Later,
    Wishes(Vec<Action>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Grip {
    #[default]
    None,
    Bar,
    Text,
    Composer,
}

#[derive(Default)]
pub struct Parts {
    conversation: Conversation,
    composer: Composer,
    card: Card,
    strips: Strips,
    work: AtWork,
    home: Option<Home>,
    has_card: bool,
    bottom: Rect,
    grip: Grip,
    asked_to_leave: Option<f64>,
}

impl Parts {
    pub fn give_back(&mut self, draft: String) {
        self.composer.give_back(draft);
    }

    pub fn wants_earlier(&self) -> bool {
        self.home.is_none() && self.conversation.is_at_start()
    }

    pub fn is_in_a_hurry(&self) -> bool {
        self.composer.is_in_a_hurry()
    }

    pub fn lay_out(&mut self, desk: &Desk, size: Size) {
        let (width, height) = (size.width.max(20), size.height.max(6));
        self.has_card = self.card.attend(desk, boxed(width).1);
        let is_airy = height >= AIRY;
        self.composer.breathe(is_airy);
        if desk.shown.is_none() && desk.side.is_none() {
            let (left, wide) = boxed(width);
            let tall = self.composer.height(wide);
            let home = Home::of(desk, width, height, tall);
            self.bottom = rect(left, home.composer_row(), wide, tall);
            self.composer.lay_out(desk, self.bottom);
            self.home = Some(home);
            self.strips.at_home(desk, width as usize);
            return;
        }
        self.home = None;
        let (left, wide) = boxed(width);
        let most = (height * 2 / 3).max(8).min(height.saturating_sub(2));
        let tall = if self.has_card {
            self.card.height(most)
        } else {
            self.composer.height(wide).min(most)
        };
        self.bottom = rect(left, height as i32 - tall as i32, wide, tall);
        if self.has_card {
            self.card.lay_out(self.bottom);
        } else {
            self.composer.lay_out(desk, self.bottom);
        }
        let above = height.saturating_sub(tall);
        let line = (left + 2, wide as usize - 4);
        self.work = AtWork::of(desk, (line.0, above as i32 - 1), line.1);
        let taken = self.work.width();
        let (top, rows) = self.strips.in_session(desk, line, above, taken);
        let gap = u32::from(is_airy);
        let whole = rect(0, top + gap as i32, width, rows.saturating_sub(gap));
        let is_busy = desk.talk().is_some_and(|talk| talk.is_busy());
        let below = if is_busy { at_work::ROWS } else { 0 };
        self.conversation.lay_out(desk, whole, below);
    }

    pub fn paint(&self, surface: &mut Surface, desk: &Desk, has_focus: bool) {
        if let Some(home) = &self.home {
            home.paint(surface, desk);
        } else {
            let now = desk.now();
            self.conversation.paint(surface, now, desk.saved.is_still);
        }
        self.strips.paint(surface);
        if self.home.is_none() {
            self.work.paint(surface, desk, &self.conversation);
        }
        if !desk.is_behind_a_dialog() {
            block::paint(surface, self.bottom, self.edge(desk, has_focus));
        }
        if self.has_card {
            self.card.paint(surface, has_focus);
        } else {
            self.composer.paint(surface, desk, has_focus);
        }
    }

    fn edge(&self, desk: &Desk, has_focus: bool) -> Color {
        let p = colors();
        match desk.choice().mode {
            _ if !has_focus => p.input_border,
            _ if self.has_card => p.yellow,
            _ if desk.is_chat() => p.accent,
            PermissionMode::AskBeforeEdits => p.accent,
            PermissionMode::AutoAcceptEdits => p.green,
            PermissionMode::Plan => p.blue,
            PermissionMode::FullAuto => p.yellow,
        }
    }

    pub fn key(&mut self, key: Stroke, desk: &Desk) -> Answer {
        if key.is_ctrl(KeyCode::C) {
            return self.copy_or_leave(desk);
        }
        if let Some(scroll) = self.scroll_of(key) {
            self.conversation.scroll(scroll);
            return Answer::Seen;
        }
        let was_in_a_hurry = self.composer.is_in_a_hurry();
        let outcome = if self.has_card {
            self.card.key(key, desk)
        } else {
            self.composer.key(key)
        };
        match outcome {
            Outcome::Does(action) => {
                self.conversation.forget_selection();
                self.conversation.scroll(Scroll::End);
                Answer::Wishes(vec![action])
            }
            Outcome::Taken if was_in_a_hurry && key.letter.is_some() => Answer::Later,
            Outcome::Taken => Answer::Seen,
            Outcome::Ignored => self.key_for_the_rest(key, desk),
        }
    }

    fn scroll_of(&self, key: Stroke) -> Option<Scroll> {
        let card_scrolls = self.has_card && self.card.is_long();
        match key.code {
            KeyCode::PageUp if !card_scrolls => Some(Scroll::Pages(-1)),
            KeyCode::PageDown if !card_scrolls => Some(Scroll::Pages(1)),
            KeyCode::Up if key.ctrl && !key.alt => Some(Scroll::Lines(-1)),
            KeyCode::Down if key.ctrl && !key.alt => Some(Scroll::Lines(1)),
            KeyCode::Home if key.ctrl => Some(Scroll::Start),
            KeyCode::End if key.ctrl => Some(Scroll::End),
            _ => None,
        }
    }

    fn key_for_the_rest(&mut self, key: Stroke, desk: &Desk) -> Answer {
        match key.code {
            KeyCode::Escape => self.escape(desk),
            KeyCode::Tab if key.shift && !key.ctrl => Answer::Wishes(vec![Action::NextMode]),
            KeyCode::T if key.ctrl && !key.alt => Answer::Wishes(vec![Action::ShowThinking]),
            KeyCode::Enter => Answer::Seen,
            _ => Answer::Ignored,
        }
    }

    fn escape(&mut self, desk: &Desk) -> Answer {
        if self.conversation.has_selection() {
            self.conversation.forget_selection();
            return Answer::Seen;
        }
        let is_busy = desk.talk().is_some_and(|talk| talk.is_busy());
        match desk.side {
            _ if is_busy => Answer::Wishes(vec![Action::Interrupt]),
            Some(_) => Answer::Wishes(vec![Action::GoBack]),
            None => Answer::Seen,
        }
    }

    fn copy_or_leave(&mut self, desk: &Desk) -> Answer {
        let written = self.composer.selected().map(str::to_owned);
        if let Some(text) = written.or_else(|| self.conversation.selected()) {
            self.conversation.forget_selection();
            return Answer::Wishes(vec![Action::Copy(text)]);
        }
        if !self.has_card && !self.composer.is_empty() {
            self.composer.clear();
            return Answer::Seen;
        }
        let now = desk.now();
        let before = self.asked_to_leave.replace(now);
        if before.is_some_and(|before| now - before < TWICE) {
            return Answer::Wishes(vec![Action::Ask(Dialog::Leave)]);
        }
        Answer::Wishes(vec![Action::Say("Press Ctrl+C again to close the app.")])
    }

    pub fn mouse(&mut self, event: &MouseEvent, desk: &Desk) -> Answer {
        match event {
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => {
                self.pressed(event, data, desk)
            }
            MouseEvent::Drag(data) => self.dragged(event, data, desk),
            MouseEvent::Released(data) => self.released(data),
            MouseEvent::Over(point) => {
                let changes = self.home.is_none() && self.conversation.point(point.x, point.y);
                if changes {
                    Answer::Seen
                } else {
                    Answer::Ignored
                }
            }
            MouseEvent::Leave => {
                self.conversation.point(-1, -1);
                Answer::Seen
            }
            MouseEvent::Wheel(way) if self.has_card && self.card.is_long() => {
                let _ = way;
                answer(self.card.mouse(event, desk))
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.conversation.scroll(Scroll::Lines(-WHEEL));
                Answer::Seen
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.conversation.scroll(Scroll::Lines(WHEEL));
                Answer::Seen
            }
            _ => Answer::Ignored,
        }
    }

    fn pressed(&mut self, event: &MouseEvent, data: &MouseEventData, desk: &Desk) -> Answer {
        let (x, y) = (data.x, data.y);
        self.conversation.forget_selection();
        self.grip = Grip::None;
        let event = MouseEvent::Pressed(match event {
            MouseEvent::DoubleClick(data) | MouseEvent::Pressed(data) => *data,
            _ => return Answer::Ignored,
        });
        if self.has_card && self.card.holds(x, y) {
            return answer(self.card.mouse(&event, desk));
        }
        if !self.has_card && self.composer.holds(x, y) {
            self.grip = Grip::Composer;
            return answer(self.composer.mouse(&event, desk));
        }
        if let Some(action) = self.strips.act_at(x, y) {
            return Answer::Wishes(vec![action]);
        }
        if let Some(home) = &self.home {
            let act = home.act_at(x, y);
            return act.map_or(Answer::Seen, |act| Answer::Wishes(vec![act]));
        }
        if let Some(action) = self.work.act_at(&self.conversation, (x, y)) {
            return Answer::Wishes(vec![action]);
        }
        if self.conversation.is_on_the_bar(x, y) {
            self.grip = Grip::Bar;
            self.conversation.point_at_the_bar(y);
        } else {
            self.grip = Grip::Text;
            self.conversation.starts_selecting(x, y);
        }
        Answer::Seen
    }

    fn dragged(&mut self, event: &MouseEvent, data: &MouseEventData, desk: &Desk) -> Answer {
        match self.grip {
            Grip::None => return Answer::Ignored,
            Grip::Composer => return answer(self.composer.mouse(event, desk)),
            Grip::Bar => self.conversation.point_at_the_bar(data.y),
            Grip::Text => {
                if let Some(rows) = self.conversation.beyond(data.y) {
                    self.conversation.scroll(Scroll::Lines(rows));
                }
                self.conversation.selects_to(data.x, data.y);
            }
        }
        Answer::Seen
    }

    fn released(&mut self, data: &MouseEventData) -> Answer {
        let grip = std::mem::take(&mut self.grip);
        if grip != Grip::Text {
            return Answer::Ignored;
        }
        if let Some(text) = self.conversation.selected() {
            return Answer::Wishes(vec![Action::Copy(text)]);
        }
        self.conversation.forget_selection();
        let act = self.conversation.act_at(data.x, data.y);
        act.map_or(Answer::Seen, |act| Answer::Wishes(vec![(*act).clone()]))
    }
}

fn answer(outcome: Outcome) -> Answer {
    match outcome {
        Outcome::Ignored => Answer::Ignored,
        Outcome::Taken => Answer::Seen,
        Outcome::Does(action) => Answer::Wishes(vec![action]),
    }
}

fn boxed(width: u32) -> (i32, u32) {
    let (left, inside) = Conversation::column(width);
    (left - 2, inside as u32 + 4)
}

fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect::with_size(x, y, width as u16, height as u16)
}
