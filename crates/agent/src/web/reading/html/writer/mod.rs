mod code;
mod links;
mod tables;

use reqwest::Url;

use crate::web::reading::html::tokens::Tag;
use crate::web::reading::html::writer::code::language;

const DEEPEST_LIST: usize = 6;
const DEEPEST_QUOTE: usize = 4;

struct Link {
    start: usize,
    leads: Option<String>,
}

struct Code {
    start: usize,
    language: String,
    depth: usize,
}

#[derive(Default)]
struct Table {
    has_heads: bool,
    row: Option<usize>,
    cells: usize,
}

pub(super) struct Writer {
    page: Url,
    base: Url,
    out: String,
    gap: usize,
    space: bool,
    fresh: bool,
    link: Option<Link>,
    code: Option<Code>,
    ticks: Option<usize>,
    lists: Vec<Option<usize>>,
    quotes: Vec<usize>,
    tables: Vec<Table>,
}

impl Writer {
    pub(super) fn new(address: &Url) -> Self {
        Self {
            page: address.clone(),
            base: address.clone(),
            out: String::new(),
            gap: 0,
            space: false,
            fresh: true,
            link: None,
            code: None,
            ticks: None,
            lists: Vec::new(),
            quotes: Vec::new(),
            tables: Vec::new(),
        }
    }

    pub(super) fn written(&self) -> &str {
        &self.out
    }

    pub(super) fn finish(mut self) -> String {
        self.end_link();
        self.end_code();
        self.out.truncate(self.out.trim_end().len());
        self.out
    }

    pub(super) fn text(&mut self, text: &str) {
        if self.code.is_some() {
            self.out += text;
            return;
        }
        for (i, word) in text.split(char::is_whitespace).enumerate() {
            self.space |= i > 0;
            if !word.is_empty() {
                self.settle();
                self.out += word;
                self.fresh = false;
            }
        }
    }

    pub(super) fn open(&mut self, tag: &Tag) {
        if self.code.is_some() {
            self.open_in_code(tag);
            return;
        }
        match tag.name.as_str() {
            "base" => {
                let base = tag.get("href").and_then(|href| self.base.join(href).ok());
                self.base = base.unwrap_or_else(|| self.base.clone());
            }
            "br" => self.new_line(1),
            "a" => {
                self.end_link();
                let leads = tag.get("href").and_then(|href| self.leads_to(href));
                self.settle();
                let start = self.out.len();
                self.link = Some(Link { start, leads });
            }
            "img" => {
                let about = tag.get("alt").map(str::trim).unwrap_or_default();
                if !about.is_empty() {
                    self.text(&format!(" [image: {about}] "));
                }
            }
            "pre" => {
                self.new_line(2);
                self.settle();
                self.code = Some(Code {
                    start: self.out.len(),
                    language: language(tag).unwrap_or_default(),
                    depth: 1,
                });
            }
            "code" | "kbd" | "samp" | "tt" if self.ticks.is_none() => {
                self.settle();
                self.ticks = Some(self.out.len());
            }
            "ul" | "ol" | "menu" => {
                self.new_line(2);
                let first = tag.get("start").and_then(|start| start.parse().ok());
                let numbers = tag.name == "ol";
                self.lists.push(numbers.then(|| first.unwrap_or(1)));
            }
            "li" => {
                self.new_line(1);
                let depth = self.lists.len().clamp(1, DEEPEST_LIST);
                let sign = match self.lists.last_mut() {
                    Some(Some(number)) => {
                        let sign = format!("{number}. ");
                        *number = number.saturating_add(1);
                        sign
                    }
                    _ => "- ".into(),
                };
                self.put(&format!("{}{sign}", "  ".repeat(depth - 1)));
            }
            "blockquote" => {
                self.new_line(2);
                self.settle();
                self.quotes.push(self.out.len());
            }
            "table" => {
                self.new_line(2);
                self.tables.push(Table::default());
            }
            "tr" => {
                self.end_row();
                self.new_line(1);
                self.settle();
                let start = self.out.len();
                if let Some(table) = self.tables.last_mut() {
                    table.row = Some(start);
                    table.cells = 0;
                }
            }
            "td" | "th" => self.cell(tag.name == "th"),
            "dd" => {
                self.new_line(1);
                self.put("  ");
            }
            name => {
                self.new_line(gap_of(name));
                if let Some(level) = heading(name) {
                    self.put(&format!("{} ", "#".repeat(level)));
                }
            }
        }
    }

    pub(super) fn close(&mut self, name: &str) {
        if self.code.is_some() {
            self.close_in_code(name);
            return;
        }
        match name {
            "a" => self.end_link(),
            "code" | "kbd" | "samp" | "tt" => self.end_ticks(),
            "ul" | "ol" | "menu" => {
                self.lists.pop();
                self.new_line(2);
            }
            "blockquote" => self.end_quote(),
            "tr" => self.end_row(),
            "table" => {
                self.end_row();
                self.tables.pop();
                self.new_line(2);
            }
            name => {
                if heading(name).is_some() && self.fresh {
                    let kept = self.out.trim_end_matches(['#', ' ']).len();
                    self.out.truncate(kept);
                }
                self.new_line(gap_of(name));
            }
        }
    }

    fn settle(&mut self) {
        if self.gap > 0 {
            self.out.truncate(self.out.trim_end_matches(' ').len());
            let there = self.out.len() - self.out.trim_end_matches('\n').len();
            for _ in there..self.gap {
                self.out.push('\n');
            }
        } else if self.space && !self.fresh && !self.out.ends_with([' ', '\n']) {
            self.out.push(' ');
        }
        self.gap = 0;
        self.space = false;
    }

    fn put(&mut self, sign: &str) {
        self.settle();
        self.out += sign;
        self.fresh = true;
    }

    fn new_line(&mut self, lines: usize) {
        if lines == 0 || self.fresh {
            return;
        }
        let in_a_cell = self.tables.last();
        if in_a_cell.is_some_and(|table| table.has_heads && table.cells > 0) {
            self.space = true;
        } else {
            let most = if self.lists.is_empty() { 2 } else { 1 };
            self.gap = self.gap.max(lines.min(most));
        }
    }

    fn end_quote(&mut self) {
        let Some(start) = self.quotes.pop() else {
            return;
        };
        let quoted = self.out.get(start..).unwrap_or_default().trim().to_owned();
        if !quoted.is_empty() && self.quotes.len() < DEEPEST_QUOTE {
            self.out.truncate(start);
            for (i, line) in quoted.lines().enumerate() {
                if i > 0 {
                    self.out.push('\n');
                }
                self.out += if line.is_empty() { ">" } else { "> " };
                self.out += line;
            }
        }
        self.new_line(2);
    }
}

fn gap_of(name: &str) -> usize {
    match name {
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "hr" | "figure" | "dl" | "section"
        | "article" | "main" | "header" | "details" | "fieldset" => 2,
        "div" | "li" | "dt" | "dd" | "figcaption" | "summary" | "caption" | "form" | "address"
        | "legend" | "option" | "tr" | "body" | "aside" => 1,
        _ => 0,
    }
}

fn heading(name: &str) -> Option<usize> {
    let level = name.strip_prefix('h')?.parse().ok()?;
    (1..=6).contains(&level).then_some(level)
}
