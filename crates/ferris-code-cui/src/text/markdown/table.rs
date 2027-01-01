use common::{Alignment, Table};

use crate::look::{bold, colors, ink};
use crate::text::markdown::runs;
use crate::text::wrapping::wrap;
use crate::text::{Row, Run};

const LEAST: usize = 5;

pub fn rows(table: &Table, width: usize) -> Vec<Row> {
    let p = colors();
    let cells: Vec<Vec<Vec<Run>>> = table
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let usual = if i == 0 { bold(p.strong) } else { ink(p.text) };
            row.iter().map(|cell| runs(cell, usual)).collect()
        })
        .collect();
    let widths = widths(&cells, width);
    if widths.is_empty() {
        return Vec::new();
    }
    let line = |[left, between, right]: [&str; 3]| {
        let parts: Vec<String> = widths.iter().map(|wide| "─".repeat(wide + 2)).collect();
        Row::of(
            format!("{left}{}{right}", parts.join(between)),
            ink(p.border),
        )
    };
    let mut rows = vec![line(["╭", "┬", "╮"])];
    for (i, row) in cells.iter().enumerate() {
        rows.extend(row_of_cells(row, &widths, &table.columns));
        if i == 0 {
            rows.push(line(["├", "┼", "┤"]));
        }
    }
    rows.push(line(["╰", "┴", "╯"]));
    rows
}

fn row_of_cells(cells: &[Vec<Run>], widths: &[usize], sides: &[Alignment]) -> Vec<Row> {
    let edge = ink(colors().border);
    let empty = Vec::new();
    let wrapped: Vec<Vec<Vec<Run>>> = widths
        .iter()
        .enumerate()
        .map(|(i, wide)| {
            let lines = wrap(cells.get(i).unwrap_or(&empty), *wide).into_iter();
            lines.map(|line| line.runs).collect()
        })
        .collect();
    let tall = wrapped.iter().map(Vec::len).max().unwrap_or(1);
    let row = |line: usize| {
        let mut row = Row::of("│", edge);
        for (i, wide) in widths.iter().enumerate() {
            let cell = Row::new(wrapped[i].get(line).cloned().unwrap_or_default());
            let space = wide.saturating_sub(cell.width());
            let before = match sides.get(i) {
                Some(Alignment::Right) => space,
                Some(Alignment::Center) => space / 2,
                _ => 0,
            };
            row.runs.push(Run::new(" ".repeat(before + 1), edge));
            row.runs.extend(cell.runs);
            let after = " ".repeat(space - before + 1);
            row.runs.push(Run::new(format!("{after}│"), edge));
        }
        row
    };
    (0..tall).map(row).collect()
}

fn widths(cells: &[Vec<Vec<Run>>], width: usize) -> Vec<usize> {
    let columns = cells.iter().map(Vec::len).max().unwrap_or(0);
    let widest = |column: usize| {
        let cells = cells.iter().filter_map(|row| row.get(column));
        let wide = cells.map(|cell| Row::new(cell.clone()).width());
        wide.max().unwrap_or(0).max(1)
    };
    let mut widths: Vec<usize> = (0..columns).map(widest).collect();
    let room = width.saturating_sub(columns * 3 + 1);
    while widths.iter().sum::<usize>() > room {
        let Some(widest) = widths.iter_mut().max().filter(|wide| **wide > LEAST) else {
            break;
        };
        *widest -= 1;
    }
    widths
}
