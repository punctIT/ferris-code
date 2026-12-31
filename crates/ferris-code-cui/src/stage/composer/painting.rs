use appcui::graphics::{CharAttribute, Character, Color, Point, Surface};
use appcui::input::MouseEvent;
use common::{PermissionMode, Thinking};

use crate::desk::{Action, Command, Desk};
use crate::look::{bold, colors, ink, on};
use crate::stage::composer::suggestions::missing_words;
use crate::stage::composer::{BEFORE, Composer, MOST_ENTRIES, MOST_ROWS, Outcome, inside};
use crate::text::width::{columns, cut, width_of};
use crate::text::wrapping::lines;
use crate::text::{Row, Run, write};

const NAMES: usize = 18;

impl Composer {
    pub fn paint(&self, surface: &mut Surface, desk: &Desk, has_focus: bool) {
        let area = self.area;
        let shown = self.entries_shown();
        for inside in 0..shown {
            let place = self.first_entry(shown) + inside;
            self.paint_entry(surface, place, area.top() + 1 + inside as i32);
        }
        self.paint_text(surface, desk, has_focus, area.top() + 1 + shown as i32);
        let row = below(desk, inside(area.width()));
        row.paint(
            surface,
            area.left() + BEFORE,
            self.last_row(),
            row.width() as u32,
        );
    }

    fn last_row(&self) -> i32 {
        self.area.bottom() - 1
    }

    fn entries_shown(&self) -> usize {
        if self.list.open {
            self.entries.len().min(MOST_ENTRIES)
        } else {
            0
        }
    }

    fn paint_entry(&self, surface: &mut Surface, place: usize, y: i32) {
        let p = colors();
        let Some(entry) = self.entries.get(place) else {
            return;
        };
        let wide = inside(self.area.width());
        let sign = &self.buffer.text()[self.list.place.start..=self.list.place.start];
        let is_chosen = place == self.list.selected;
        let name = cut(&format!("{sign}{}", entry.name), NAMES.min(wide));
        let space = " ".repeat((NAMES + 1).saturating_sub(width_of(&name)));
        let about = entry.about.lines().next().unwrap_or_default();
        let about = cut(about, wide.saturating_sub(NAMES + 2));
        let (name_look, about_look) = if is_chosen {
            (bold(p.accent_text), ink(p.text))
        } else {
            (ink(p.text), ink(p.muted))
        };
        let mut row = Row::new(vec![
            Run::new(name, name_look),
            Run::new(space, about_look),
            Run::new(about, about_look),
        ]);
        row.back = is_chosen.then_some(p.selected);
        row.paint(surface, self.area.left() + BEFORE, y, wide as u32);
    }

    fn paint_text(&self, surface: &mut Surface, desk: &Desk, has_focus: bool, top: i32) {
        let p = colors();
        let left = self.area.left() + BEFORE;
        let width = inside(self.area.width());
        let text = self.buffer.text();
        if text.is_empty() {
            write(surface, left, top, &cut(hint(desk), width), ink(p.muted));
        }
        let selected = self.buffer.selection().unwrap_or(0..0);
        let rows = lines(text, width);
        let shown = rows.iter().skip(self.first_row).take(MOST_ROWS);
        for (y, line) in (top..).zip(shown) {
            let mut x = left;
            for (at, c) in text[line.clone()].char_indices() {
                let is_selected = selected.contains(&(line.start + at));
                let look = if is_selected {
                    on(p.input_border, p.strong)
                } else {
                    ink(p.text)
                };
                put(surface, x, y, c, look);
                x += columns(c) as i32;
            }
        }
        let (row, column) = self.buffer.spot(width);
        let y = top + (row - self.first_row.min(row)) as i32;
        let x = left + column.min(width) as i32;
        if let Some(words) = missing_words(text, desk) {
            let room = width.saturating_sub(column);
            write(surface, x, y, &cut(&words, room), ink(p.muted));
        }
        if has_focus {
            surface.set_cursor(x, y);
        }
    }

    pub fn mouse(&mut self, event: &MouseEvent, desk: &Desk) -> Outcome {
        match event {
            MouseEvent::Pressed(data) if data.y == self.last_row() => {
                let row = below(desk, inside(self.area.width()));
                let column = usize::try_from(data.x - self.area.left() - BEFORE);
                let act = column.ok().and_then(|column| row.act_at(column));
                act.map_or(Outcome::Taken, |act| Outcome::Does((**act).clone()))
            }
            MouseEvent::Pressed(data) => {
                let shown = self.entries_shown();
                let inside = usize::try_from(data.y - self.area.top() - 1).unwrap_or(0);
                if inside < shown {
                    self.list.selected = self.first_entry(shown) + inside;
                    return self.pick(true);
                }
                self.point(data.x, data.y, false);
                Outcome::Taken
            }
            MouseEvent::Drag(data) => {
                self.point(data.x, data.y, true);
                Outcome::Taken
            }
            _ => Outcome::Ignored,
        }
    }

    fn point(&mut self, x: i32, y: i32, selects: bool) {
        let top = self.area.top() + 1 + self.entries_shown() as i32;
        let row = usize::try_from(y - top).unwrap_or(0) + self.first_row;
        let left = self.area.left() + BEFORE;
        let column = usize::try_from(x - left).unwrap_or(0);
        let width = inside(self.area.width());
        let place = self.buffer.place_at(row, column, width);
        self.buffer.point_at(place, selects);
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.area.contains(Point::new(x, y))
    }
}

fn put(surface: &mut Surface, x: i32, y: i32, c: char, look: CharAttribute) {
    if columns(c) > 0 {
        surface.write_char(x, y, Character::with_attributes(c, look));
    }
}

fn hint(desk: &Desk) -> &'static str {
    let talk = desk.talk();
    match desk.side {
        Some(_) if talk.is_some_and(|talk| talk.summary.aside) => {
            "Ask on the side. It stays out of the conversation"
        }
        Some(_) => "Tell this agent something. It reads it while it works",
        None if talk.is_some_and(|talk| talk.is_busy()) => {
            "Write more. The agent reads it while it works"
        }
        None if desk.shown.is_some() && !desk.is_chat() => {
            "Write a message, / for commands, @ for agents"
        }
        None if desk.is_chat() => "Write a message, / for commands",
        None => "Describe what to build or fix, / for commands",
    }
}

fn mode_run(mode: PermissionMode) -> Run {
    let p = colors();
    let color = match mode {
        PermissionMode::AskBeforeEdits => p.muted,
        PermissionMode::AutoAcceptEdits => p.green,
        PermissionMode::Plan => p.blue,
        PermissionMode::FullAuto => p.yellow,
    };
    Run::new(mode.label(), ink(color)).doing(Action::Run(Command::Mode))
}

fn below(desk: &Desk, width: usize) -> Row {
    let mut row = choices(desk, width);
    let mode = mode_run(desk.choice().mode);
    if !desk.is_chat() && row.width() + width_of(&mode.text) + 2 < width {
        row.put_at_end(vec![mode], width);
    }
    row
}

fn choices(desk: &Desk, most: usize) -> Row {
    let p = colors();
    let choice = desk.choice();
    let model = desk.store.model(&choice.model);
    let run = |text: String, color: Color, command| {
        Run::new(text, ink(color)).doing(Action::Run(command))
    };
    let name = model.map_or("no model yet", |model| model.short.as_str());
    let name = cut(name, most.saturating_sub(2).min(34));
    let mut runs = vec![run(name, p.secondary, Command::Model)];
    let Some(model) = model else {
        return Row::new(runs);
    };
    if model.thinking != Thinking::Never {
        let text = if choice.thinking {
            " · thinking"
        } else {
            " · no thinking"
        };
        runs.push(run(text.to_owned(), p.muted, Command::Thinking));
    }
    if let Some(effort) = choice.effort_of(model.thinking, &model.efforts) {
        let text = format!(" · {}", effort.label().to_lowercase());
        runs.push(run(text, p.muted, Command::Effort));
    }
    while runs.len() > 1 && Row::new(runs.clone()).width() + 22 > most {
        runs.pop();
    }
    Row::new(runs)
}
