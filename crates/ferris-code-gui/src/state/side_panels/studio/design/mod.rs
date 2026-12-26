mod history;
mod saving;

use std::cmp::Reverse;
use std::ops::Range;

use crate::platform::web::GUEST;
use crate::state::side_panels::studio::design::history::{History, Kind};
use crate::state::side_panels::studio::design::saving::Saving;
use crate::state::side_panels::studio::markup::{Markup, Part};
use crate::state::side_panels::studio::stage::{Edit, Look, Order, Rules, Screen};
use crate::state::side_panels::studio::style;

const WORDS_TO_TELL: usize = 40;

#[derive(Default)]
pub struct Design {
    pub(super) chosen: Option<usize>,
    pub(super) text: String,
    pub(super) edition: u64,
    markup: Markup,
    width: Option<u32>,
    version: u64,
    history: History,
    saving: Saving,
    is_shown: bool,
    has_new_parts: bool,
}

impl Design {
    pub fn follow(&mut self, version: u64, text: &str) -> bool {
        if self.version == version {
            return false;
        }
        self.version = version;
        let saved = self.saving.answered();
        if saved.is_some_and(|saved| saved == text) || self.text == text {
            return false;
        }
        self.history.forget();
        self.saving.give_up();
        self.put(text.to_owned());
        self.show_again(None);
        true
    }

    fn put(&mut self, text: String) {
        self.markup = Markup::read(&text);
        self.text = text;
    }

    pub(super) fn show_again(&mut self, chosen: Option<usize>) {
        self.is_shown = false;
        self.has_new_parts = false;
        self.chosen = chosen;
    }

    pub fn width(&self) -> u32 {
        let own = || self.markup.width(&self.text);
        let width = self.width.or_else(own);
        width.unwrap_or(Screen::Computer.width())
    }

    pub(super) fn fit(&mut self, screen: Screen) {
        self.width = None;
        if Screen::of(self.width()) != screen {
            self.width = Some(screen.width());
        }
        self.is_shown = false;
    }

    pub(super) fn is_known(&self) -> bool {
        self.version != 0
    }

    pub(super) fn in_use(&self) -> String {
        self.markup.with_script(&self.text, GUEST)
    }

    pub(super) fn show(&mut self) -> Option<Order> {
        if self.is_shown || !self.is_known() {
            return None;
        }
        self.is_shown = true;
        self.edition += 1;
        Some(Order::Show {
            html: self.markup.numbered(&self.text),
            width: self.width(),
            part: self.chosen,
            edition: self.edition,
        })
    }

    pub(super) fn is_seen_in(&self, edition: Option<u64>) -> bool {
        self.is_shown && edition == Some(self.edition)
    }

    pub(super) fn edit(&mut self, now: f64, edit: Edit) {
        let kind = match &edit {
            Edit::Styled(looks) => {
                let names = |look: &Look| look.rules.iter().map(|(name, _)| name.clone()).collect();
                Kind::Looks(looks.iter().map(|look| (look.part, names(look))).collect())
            }
            Edit::Written { part, .. } => Kind::Words(*part),
            _ => Kind::Shape,
        };
        let before = self.text.clone();
        match edit {
            Edit::Styled(looks) => self.dress(looks),
            Edit::Written { part, html, looks } => {
                self.dress(looks);
                self.write(part, &html);
            }
            Edit::Placed {
                part,
                beside,
                after,
                rules,
            } => self.place(part, &rules, beside, after),
            Edit::Copied(look) => self.copy(&look),
            Edit::Added(html) => {
                let at = self.markup.end_of_page(&self.text);
                self.insert(at, &html);
            }
            Edit::Removed { part, looks } => {
                self.dress(looks);
                self.remove(part);
            }
        }
        if self.text != before {
            self.history.keep(&before, kind, now);
            self.saving.changed(now);
        }
    }

    pub(super) fn rest(&mut self) {
        if self.has_new_parts {
            self.show_again(self.chosen);
        }
    }

    fn change(&mut self, range: Range<usize>, new: &str) {
        let mut text = std::mem::take(&mut self.text);
        text.replace_range(range, new);
        self.put(text);
    }

    fn dress(&mut self, mut looks: Vec<Look>) {
        looks.sort_by_key(|look| Reverse(look.part));
        let mut text = std::mem::take(&mut self.text);
        for look in &looks {
            if let Some(part) = self.markup.parts.get(look.part) {
                let tag = style::with(&text[part.open.clone()], &look.rules);
                text.replace_range(part.open.clone(), &tag);
            }
        }
        self.put(text);
    }

    fn write(&mut self, part: usize, html: &str) {
        if let Some(inside) = self.markup.inside(part) {
            let before = self.markup.parts.len();
            self.change(inside, html);
            self.has_new_parts |= self.markup.parts.len() != before;
        }
    }

    fn dressed(&self, part: &Part, rules: &Rules) -> String {
        let tag = style::with(&self.text[part.open.clone()], rules);
        tag + &self.text[part.open.end..part.close.end]
    }

    fn insert(&mut self, at: usize, html: &str) {
        self.change(at..at, html);
        self.show_again(self.markup.starting_at(at));
    }

    fn copy(&mut self, look: &Look) {
        if let Some(part) = self.markup.parts.get(look.part) {
            let (at, copy) = (part.whole().end, self.dressed(part, &look.rules));
            self.insert(at, &copy);
        }
    }

    fn place(&mut self, part: usize, rules: &Rules, beside: usize, after: bool) {
        let parts = &self.markup.parts;
        let (Some(part), Some(beside)) = (parts.get(part), parts.get(beside)) else {
            return;
        };
        let (from, beside) = (part.whole(), beside.whole());
        let to = if after { beside.end } else { beside.start };
        if (from.start + 1..from.end).contains(&to) {
            return;
        }
        let moved = self.dressed(part, rules);
        self.change(from.clone(), "");
        let to = if to >= from.end { to - from.len() } else { to };
        self.insert(to, &moved);
    }

    fn remove(&mut self, part: usize) {
        if let Some(part) = self.markup.parts.get(part) {
            self.change(part.whole(), "");
            self.show_again(None);
        }
    }

    pub fn can_go(&self) -> (bool, bool) {
        self.history.can_go()
    }

    pub(super) fn step(&mut self, now: f64, back: bool) {
        let text = if back {
            self.history.step_back(&self.text)
        } else {
            self.history.step_forward(&self.text)
        };
        if let Some(text) = text {
            let before = self.markup.parts.len();
            self.put(text);
            let is_same = self.markup.parts.len() == before;
            self.show_again(self.chosen.filter(|_| is_same));
            self.saving.changed(now);
        }
    }

    pub fn is_saved(&self) -> bool {
        self.saving.is_done()
    }

    pub fn save_in(&self, now: f64) -> Option<f64> {
        self.saving.wait(now)
    }

    pub fn save(&mut self, now: f64) -> (String, u64) {
        (self.saving.send(now, &self.text), self.version)
    }

    pub(super) fn about(&self, path: &str, part: usize) -> Option<String> {
        let name = &self.markup.parts.get(part)?.name;
        let words = self.markup.words(&self.text, part);
        let short: String = words.chars().take(WORDS_TO_TELL).collect();
        let words = if short.is_empty() {
            short
        } else {
            format!(" \"{short}\"")
        };
        Some(format!("In `{path}`, change the <{name}>{words}: "))
    }
}
