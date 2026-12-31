use std::rc::Rc;

use appcui::graphics::{CharAttribute, Character, Color, Surface};

use crate::desk::Action;
use crate::text::width::{columns, width_of};

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub text: String,
    pub look: CharAttribute,
    pub act: Option<Rc<Action>>,
}

impl Run {
    pub fn new(text: impl Into<String>, look: CharAttribute) -> Self {
        Self {
            text: text.into(),
            look,
            act: None,
        }
    }

    pub fn doing(mut self, act: Action) -> Self {
        self.act = Some(Rc::new(act));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub runs: Vec<Run>,
    pub back: Option<Color>,
    pub back_from: u16,
    pub gutter: u16,
    pub act: Option<Rc<Action>>,
    pub goes_on: Option<&'static str>,
    pub pulses: bool,
}

impl Row {
    pub fn new(runs: Vec<Run>) -> Self {
        Self {
            runs,
            ..Self::default()
        }
    }

    pub fn of(text: impl Into<String>, look: CharAttribute) -> Self {
        Self::new(vec![Run::new(text, look)])
    }

    pub fn doing(mut self, act: Action) -> Self {
        self.act = Some(Rc::new(act));
        self
    }

    pub fn on(mut self, back: Color, from: u16) -> Self {
        (self.back, self.back_from) = (Some(back), from);
        self
    }

    pub fn width(&self) -> usize {
        self.runs.iter().map(|run| width_of(&run.text)).sum()
    }

    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }

    pub fn act_at(&self, column: usize) -> Option<&Rc<Action>> {
        let mut end = 0;
        let under = self.runs.iter().find(|run| {
            end += width_of(&run.text);
            column < end
        });
        under.and_then(|run| run.act.as_ref()).or(self.act.as_ref())
    }

    pub fn put_before(&mut self, runs: &[Run]) {
        self.gutter += width_of_runs(runs);
        self.runs.splice(..0, runs.iter().cloned());
    }

    pub fn indent(&mut self, runs: &[Run], is_text: bool) {
        let wide = width_of_runs(runs);
        self.back_from += wide;
        if self.gutter > 0 || !is_text {
            self.gutter += wide;
        }
        self.runs.splice(..0, runs.iter().cloned());
    }

    pub fn put_at_end(&mut self, end: Vec<Run>, width: usize) {
        let taken: usize = end.iter().map(|run| width_of(&run.text)).sum();
        let space = width.saturating_sub(self.width() + taken);
        let plain = CharAttribute::with_fore_color(Color::Transparent);
        self.runs.push(Run::new(" ".repeat(space), plain));
        self.runs.extend(end);
    }

    pub fn paint(&self, surface: &mut Surface, x: i32, y: i32, width: u32) {
        if let Some(back) = self.back {
            let from = i32::from(self.back_from);
            let space = Character::with_attributes(' ', CharAttribute::with_color(back, back));
            let wide = width.saturating_sub(u32::from(self.back_from));
            surface.fill_horizontal_line_with_size(x + from, y, wide, space);
        }
        let mut at = x;
        for run in &self.runs {
            at = write(surface, at, y, &run.text, run.look);
        }
    }
}

fn width_of_runs(runs: &[Run]) -> u16 {
    runs.iter().map(|run| width_of(&run.text) as u16).sum()
}

pub fn write(surface: &mut Surface, x: i32, y: i32, text: &str, look: CharAttribute) -> i32 {
    let mut at = x;
    for c in text.chars() {
        let wide = columns(c);
        if wide > 0 {
            surface.write_char(at, y, Character::with_attributes(c, look));
        }
        at += wide as i32;
    }
    at
}
