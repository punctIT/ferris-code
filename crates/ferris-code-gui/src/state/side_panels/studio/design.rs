use std::ops::Range;

use eframe::egui::Color32;

use crate::platform::web::GUEST;
use crate::state::side_panels::studio::markup::Markup;
use crate::state::side_panels::studio::stage::{Order, Picked, Screen};
use crate::state::side_panels::studio::style;

const TO_SAVE: f64 = 0.4;
const TO_ANSWER: f64 = 5.0;
const ONE_CHANGE: f64 = 1.0;
const MOST_BEFORE: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Words,
    Rule(&'static str),
    Shape,
}

struct Change {
    part: usize,
    kind: Kind,
    at: f64,
}

#[derive(Debug, Clone)]
pub enum Rule {
    Color(Color32),
    Back(Color32),
    Size(f32),
    Bold(bool),
    Align(&'static str),
    Padding(f32),
    Corners(f32),
}

impl Rule {
    fn written(&self) -> (&'static str, String) {
        let color = |c: Color32| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        let pixels = |points: f32| format!("{}px", points.round());
        match self {
            Self::Color(c) => ("color", color(*c)),
            Self::Back(c) => ("background", color(*c)),
            Self::Size(points) => ("font-size", pixels(*points)),
            Self::Bold(true) => ("font-weight", "700".into()),
            Self::Bold(false) => ("font-weight", "400".into()),
            Self::Align(side) => ("text-align", (*side).into()),
            Self::Padding(points) => ("padding", pixels(*points)),
            Self::Corners(points) => ("border-radius", pixels(*points)),
        }
    }

    fn put_in(self, look: &mut Picked) {
        match self {
            Self::Color(c) => look.color = [c.r(), c.g(), c.b(), 255],
            Self::Back(c) => look.back = [c.r(), c.g(), c.b(), 255],
            Self::Size(points) => look.size = points,
            Self::Bold(bold) => look.weight = if bold { 700.0 } else { 400.0 },
            Self::Align(side) => side.clone_into(&mut look.align),
            Self::Padding(points) => look.padding = points,
            Self::Corners(points) => look.corners = points,
        }
    }
}

pub struct Chosen {
    pub look: Picked,
    pub name: String,
    words: Option<Range<usize>>,
}

#[derive(Default)]
pub struct Design {
    pub chosen: Option<Chosen>,
    pub(super) text: String,
    pub(super) markup: Markup,
    width: Option<u32>,
    version: u64,
    before: Vec<String>,
    last: Option<Change>,
    is_shown: bool,
    orders: Vec<Order>,
    to_save: Option<f64>,
    saving: Option<(String, f64)>,
}

impl Design {
    pub fn follow(&mut self, version: u64, text: &str) -> bool {
        if self.version == version {
            return false;
        }
        self.version = version;
        let saved = self.saving.take();
        if saved.is_some_and(|(saved, _)| saved == text) || self.text == text {
            return false;
        }
        self.before.clear();
        self.to_save = None;
        self.put(text.to_owned());
        self.show_again(None);
        true
    }

    fn put(&mut self, text: String) {
        self.markup = Markup::read(&text);
        self.text = text;
    }

    fn show_again(&mut self, part: Option<usize>) {
        self.is_shown = false;
        match (part, &mut self.chosen) {
            (Some(part), Some(chosen)) => {
                chosen.look.part = part;
                chosen.words = self.markup.words(&self.text, part);
            }
            _ => self.chosen = None,
        }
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

    pub(super) fn picked(&mut self, look: Picked) {
        self.chosen = self.markup.parts.get(look.part).map(|part| Chosen {
            name: part.name.clone(),
            words: self.markup.words(&self.text, look.part),
            look,
        });
    }

    pub(super) fn unshown(&mut self) {
        self.show_again(None);
    }

    pub(super) fn is_known(&self) -> bool {
        self.version != 0
    }

    pub(super) fn in_use(&self) -> String {
        self.markup.with_script(&self.text, GUEST)
    }

    pub(super) fn orders(&mut self) -> Vec<Order> {
        let orders = std::mem::take(&mut self.orders);
        if self.is_shown || !self.is_known() {
            return orders;
        }
        self.is_shown = true;
        vec![Order::Show {
            html: self.markup.numbered(&self.text),
            width: self.width(),
            part: self.chosen.as_ref().map(|chosen| chosen.look.part),
        }]
    }

    fn change(&mut self, part: usize, kind: Kind, now: f64, text: String) {
        let same = self.last.as_ref().is_some_and(|last| {
            kind != Kind::Shape
                && (last.part, last.kind) == (part, kind)
                && now - last.at < ONE_CHANGE
        });
        if !same {
            self.before.push(self.text.clone());
            if self.before.len() > MOST_BEFORE {
                self.before.remove(0);
            }
        }
        self.last = Some(Change {
            part,
            kind,
            at: now,
        });
        self.put(text);
        self.to_save = Some(now + TO_SAVE);
    }

    fn with(&self, range: Range<usize>, new: &str) -> String {
        format!(
            "{}{new}{}",
            &self.text[..range.start],
            &self.text[range.end..]
        )
    }

    pub fn words(&self) -> Option<&str> {
        let chosen = self.chosen.as_ref()?;
        chosen.words.as_ref().and(chosen.look.text.as_deref())
    }

    pub fn reword(&mut self, now: f64, words: &str) {
        let Some(chosen) = &mut self.chosen else {
            return;
        };
        let Some(range) = chosen.words.clone() else {
            return;
        };
        let part = chosen.look.part;
        let written = words.replace('&', "&amp;").replace('<', "&lt;");
        chosen.words = Some(range.start..range.start + written.len());
        chosen.look.text = Some(words.to_owned());
        let text = self.with(range, &written);
        self.change(part, Kind::Words, now, text);
        self.orders.push(Order::Reword(words.to_owned()));
    }

    pub fn restyle(&mut self, now: f64, rule: Rule) {
        let Some(chosen) = &self.chosen else {
            return;
        };
        let part = chosen.look.part;
        let Some(open) = self.markup.parts.get(part).map(|part| part.open.clone()) else {
            return;
        };
        let (name, value) = rule.written();
        let (tag, style) = style::with(&self.text[open.clone()], name, &value);
        let text = self.with(open, &tag);
        self.change(part, Kind::Rule(name), now, text);
        let words = self.markup.words(&self.text, part);
        if let Some(chosen) = &mut self.chosen {
            rule.put_in(&mut chosen.look);
            chosen.words = chosen.words.as_ref().and(words);
        }
        self.orders.push(Order::Restyle { part, style });
    }

    pub fn can_move(&self) -> bool {
        let part = self.chosen.as_ref();
        part.is_some_and(|part| !matches!(part.name.as_str(), "html" | "body"))
    }

    fn chosen_part(&self) -> Option<usize> {
        let chosen = self.chosen.as_ref().filter(|_| self.can_move())?;
        Some(chosen.look.part)
    }

    pub fn remove(&mut self, now: f64) {
        if let Some(part) = self.chosen_part() {
            let text = self.with(self.markup.parts[part].whole(), "");
            self.change(part, Kind::Shape, now, text);
            self.show_again(None);
        }
    }

    pub fn copy(&mut self, now: f64) {
        if let Some(part) = self.chosen_part() {
            let whole = self.markup.parts[part].whole();
            let copy = self.text[whole.clone()].to_owned();
            let text = self.with(whole.end..whole.end, &copy);
            self.change(part, Kind::Shape, now, text);
            self.show_again(self.markup.starting_at(whole.end));
        }
    }

    pub fn shift(&mut self, now: f64, before: bool) {
        let Some(part) = self.chosen_part() else {
            return;
        };
        let Some(other) = self.markup.next_to(part, before) else {
            return;
        };
        let (mine, other) = (
            self.markup.parts[part].whole(),
            self.markup.parts[other].whole(),
        );
        let (first, second) = if before { (other, mine) } else { (mine, other) };
        let between = &self.text[first.end..second.start];
        let (one, two) = (&self.text[first.clone()], &self.text[second.clone()]);
        let new = format!("{two}{between}{one}");
        let at = if before {
            first.start
        } else {
            first.start + two.len() + between.len()
        };
        let text = self.with(first.start..second.end, &new);
        self.change(part, Kind::Shape, now, text);
        self.show_again(self.markup.starting_at(at));
    }

    pub fn choose_around(&mut self) {
        let chosen = self.chosen_part();
        let around = chosen.and_then(|part| self.markup.parts[part].parent);
        if around.is_some() {
            self.orders.push(Order::Choose(around));
        }
    }

    pub fn leave(&mut self) {
        self.chosen = None;
        self.orders.push(Order::Choose(None));
    }

    pub fn can_undo(&self) -> bool {
        !self.before.is_empty()
    }

    pub fn undo(&mut self, now: f64) {
        if let Some(text) = self.before.pop() {
            self.last = None;
            self.put(text);
            self.show_again(None);
            self.to_save = Some(now + TO_SAVE);
        }
    }

    pub fn is_saved(&self) -> bool {
        self.to_save.is_none() && self.saving.is_none()
    }

    pub fn save_in(&self, now: f64) -> Option<f64> {
        let due = match &self.saving {
            Some((_, since)) => Some(since + TO_ANSWER),
            None => self.to_save,
        };
        due.map(|due| (due - now).max(0.0))
    }

    pub fn save(&mut self, now: f64) -> (String, u64) {
        let text = match self.saving.take() {
            Some((text, _)) => text,
            None => {
                self.to_save = None;
                self.text.clone()
            }
        };
        self.saving = Some((text.clone(), now));
        (text, self.version)
    }

    pub fn about_the_chosen(&self, path: &str) -> Option<String> {
        let chosen = self.chosen.as_ref()?;
        let words = self.words().map(|words| {
            let short: String = words.chars().take(40).collect();
            format!(" \"{short}\"")
        });
        let (name, words) = (&chosen.name, words.unwrap_or_default());
        Some(format!("In `{path}`, change the <{name}>{words}: "))
    }
}
