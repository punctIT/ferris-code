use std::rc::Rc;

use appcui::graphics::{Character, Color, Surface};

use crate::desk::Action;
use crate::look::{colors, ink, on};
use crate::text::width::width_of;
use crate::text::{Row, write};

struct Stop {
    row: usize,
    from: usize,
    to: usize,
    act: Rc<Action>,
}

#[derive(Default)]
pub struct Listing {
    rows: Vec<Row>,
    stops: Vec<Stop>,
    chosen: Option<Rc<Action>>,
    first: usize,
    width: usize,
    height: usize,
    pointed: Option<usize>,
}

impl Listing {
    pub fn fill(&mut self, rows: Vec<Row>, width: usize) {
        self.stops = rows
            .iter()
            .enumerate()
            .flat_map(|(row, line)| stops_of(row, line, width))
            .collect();
        let place = self.place();
        self.rows = rows;
        self.width = width;
        self.chosen = self.stops.get(place).map(|stop| stop.act.clone());
    }

    pub fn resize(&mut self, height: usize) {
        self.height = height;
        self.first = self.first.min(self.last_first());
    }

    fn place(&self) -> usize {
        let chosen = self.chosen.as_ref();
        let same = |stop: &Stop| chosen.is_some_and(|act| *act == stop.act);
        self.stops.iter().position(same).unwrap_or(0)
    }

    fn last_first(&self) -> usize {
        self.rows.len().saturating_sub(self.height)
    }

    pub fn scroll(&mut self, rows: isize) {
        let first = self.first.saturating_add_signed(rows);
        self.first = first.min(self.last_first());
    }

    pub fn page(&self) -> isize {
        self.height.saturating_sub(1).max(1) as isize
    }

    pub fn step(&mut self, forward: bool) {
        let place = self.place();
        let next = if forward {
            place + 1
        } else {
            place.wrapping_sub(1)
        };
        let far = |stop: &Stop| {
            let shown = self.first..self.first + self.height;
            let distance = stop.row.abs_diff(if forward {
                shown.end.saturating_sub(1)
            } else {
                shown.start
            });
            !shown.contains(&stop.row) && distance > self.height / 2
        };
        match self.stops.get(next).filter(|stop| !far(stop)) {
            Some(stop) => {
                let row = stop.row;
                self.chosen = Some(stop.act.clone());
                self.show(row);
            }
            None => self.scroll(if forward { 1 } else { -1 }),
        }
    }

    fn show(&mut self, row: usize) {
        if row < self.first {
            self.first = row;
        } else if row >= self.first + self.height {
            self.first = row + 1 - self.height.max(1);
        }
    }

    pub fn chosen(&self) -> Option<Action> {
        self.stops.get(self.place()).map(|stop| (*stop.act).clone())
    }

    pub fn press(&mut self, x: i32, y: i32) -> Option<Action> {
        let row = self.row_at(y)?;
        let column = usize::try_from(x).ok()?;
        let act = self.rows[row].act_at(column)?.clone();
        self.chosen = Some(act.clone());
        Some((*act).clone())
    }

    pub fn point(&mut self, x: i32, y: i32) -> bool {
        let row = self.row_at(y);
        let column = usize::try_from(x).ok();
        let does = |row: &usize| column.is_some_and(|x| self.rows[*row].act_at(x).is_some());
        let row = row.filter(does);
        std::mem::replace(&mut self.pointed, row) != row
    }

    fn row_at(&self, y: i32) -> Option<usize> {
        let inside = usize::try_from(y).ok().filter(|y| *y < self.height)?;
        let row = self.first + inside;
        (row < self.rows.len()).then_some(row)
    }

    pub fn paint(&self, surface: &mut Surface, has_focus: bool) {
        let p = colors();
        let shown = self.rows.iter().enumerate().skip(self.first);
        for (y, (place, row)) in (0..).zip(shown.take(self.height)) {
            if let Some(back) = row.back.filter(|_| row.back_from == 0) {
                let space = Character::with_attributes(' ', on(back, back));
                surface.fill_horizontal_line_with_size(-1, y, self.width as u32 + 2, space);
            }
            row.paint(surface, 0, y, self.width as u32);
            if self.pointed == Some(place) {
                shade(surface, y, 0, self.width, p.selected);
            }
        }
        if let Some(stop) = self.stops.get(self.place()).filter(|_| has_focus) {
            let y = stop.row as i32 - self.first as i32;
            if (0..self.height as i32).contains(&y) {
                shade(surface, y, stop.from, stop.to, p.input_border);
            }
        }
        self.paint_bar(surface);
    }

    fn paint_bar(&self, surface: &mut Surface) {
        let (count, height) = (self.rows.len(), self.height);
        if count <= height || height == 0 {
            return;
        }
        let long = (height * height / count).max(1);
        let place = self.first * (height - long) / self.last_first().max(1);
        for y in place..place + long {
            write(
                surface,
                self.width as i32 + 1,
                y as i32,
                "▐",
                ink(colors().input_border),
            );
        }
    }
}

fn stops_of(row: usize, line: &Row, width: usize) -> Vec<Stop> {
    let mut stops: Vec<Stop> = Vec::new();
    if let Some(act) = &line.act {
        stops.push(Stop {
            row,
            from: 0,
            to: width,
            act: act.clone(),
        });
    }
    let mut from = 0;
    for run in &line.runs {
        let to = from + width_of(&run.text);
        if let Some(act) = &run.act {
            match stops.last_mut().filter(|stop| Rc::ptr_eq(&stop.act, act)) {
                Some(same) => same.to = to,
                None => stops.push(Stop {
                    row,
                    from,
                    to,
                    act: act.clone(),
                }),
            }
        }
        from = to;
    }
    stops
}

fn shade(surface: &mut Surface, y: i32, from: usize, to: usize, back: Color) {
    for x in from as i32..to as i32 {
        if let Some(known) = surface.char(x, y).copied() {
            let shaded = Character {
                background: back,
                ..known
            };
            surface.write_char(x, y, shaded);
        }
    }
}
