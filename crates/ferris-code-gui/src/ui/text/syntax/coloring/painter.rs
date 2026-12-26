use std::sync::Arc;

use eframe::egui::Color32;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, HighlightState, Style, Theme};
use syntect::parsing::{ParseState, SyntaxReference, SyntaxSet};

use crate::ui::text::syntax::coloring::{Lines, Order};
use crate::ui::text::syntax::colors::build_theme;
use crate::ui::text::syntax::{Span, languages};

const MOST_BYTES: usize = 2 << 20;
const LONGEST_LINE: usize = 4_000;
const TEXTS_THAT_GROW: usize = 4;

#[derive(Default)]
pub(super) struct Painter {
    syntaxes: Option<SyntaxSet>,
    colors: Option<Arc<Colors>>,
    growing: Vec<Growing>,
}

struct Colors {
    look: u64,
    theme: Theme,
    plain: Color32,
}

struct Growing {
    key: u64,
    lang: String,
    colors: Arc<Colors>,
    whole_lines: String,
    colored: Vec<Arc<[Span]>>,
    state: (HighlightState, ParseState),
}

impl Painter {
    pub(super) fn is_rested(&self) -> bool {
        self.syntaxes.is_none()
    }

    pub(super) fn color(&mut self, order: &Order) -> (Lines, Option<u64>) {
        let colors = self.colors_for(order);
        let plain = || order.text.split('\n').map(|line| plain(line, colors.plain));
        if order.text.len() > MOST_BYTES {
            return (Arc::new(plain().collect()), None);
        }
        let syntaxes = self.syntaxes.get_or_insert_with(languages::copy);
        let begins_last = order.text.rfind('\n').map_or(0, |end| end + 1);
        let (whole_lines, last) = order.text.split_at(begins_last);
        let grown = self.growing.iter().position(|text| text.grew_into(order));
        let (mut text, older) = if let Some(place) = grown {
            let text = self.growing.remove(place);
            let older = Some(text.key).filter(|older| *older != order.key);
            (text, older)
        } else {
            let first = order.text.split('\n').next().unwrap_or_default();
            let syntax = languages::find(syntaxes, &order.lang)
                .or_else(|| languages::guess(syntaxes, first));
            let Some(syntax) = syntax else {
                return (Arc::new(plain().collect()), None);
            };
            (Growing::new(order, syntax, &colors), None)
        };
        let lines = text.go_on(whole_lines, last, syntaxes);
        text.key = order.key;
        self.growing.truncate(TEXTS_THAT_GROW - 1);
        self.growing.insert(0, text);
        (lines, older)
    }

    fn colors_for(&mut self, order: &Order) -> Arc<Colors> {
        let known = self.colors.as_ref();
        if let Some(known) = known.filter(|known| known.look == order.look) {
            return known.clone();
        }
        let colors = Arc::new(Colors {
            look: order.look,
            theme: build_theme(&order.palette),
            plain: order.palette.code_text,
        });
        self.colors = Some(colors.clone());
        colors
    }
}

impl Growing {
    fn new(order: &Order, syntax: &SyntaxReference, colors: &Arc<Colors>) -> Self {
        let state = HighlightLines::new(syntax, &colors.theme).state();
        Self {
            key: order.key,
            lang: order.lang.clone(),
            colors: colors.clone(),
            whole_lines: String::new(),
            colored: Vec::new(),
            state,
        }
    }

    fn grew_into(&self, order: &Order) -> bool {
        !self.whole_lines.is_empty()
            && self.colors.look == order.look
            && self.lang == order.lang
            && order.text.starts_with(&self.whole_lines)
    }

    fn go_on(&mut self, whole_lines: &str, last: &str, syntaxes: &SyntaxSet) -> Lines {
        let Colors { theme, plain, .. } = &*self.colors;
        let (highlight, parse) = self.state.clone();
        let mut highlighter = HighlightLines::from_state(theme, highlight, parse);
        for line in whole_lines[self.whole_lines.len()..].split_inclusive('\n') {
            let colored = color(&mut highlighter, line, syntaxes, *plain);
            self.colored.push(colored);
        }
        let known = self.whole_lines.len();
        self.whole_lines.push_str(&whole_lines[known..]);
        self.state = highlighter.state();
        let (highlight, parse) = self.state.clone();
        let mut highlighter = HighlightLines::from_state(theme, highlight, parse);
        let last = color(&mut highlighter, &format!("{last}\n"), syntaxes, *plain);
        Arc::new(self.colored.iter().cloned().chain([last]).collect())
    }
}

fn color(
    highlighter: &mut HighlightLines<'_>,
    line: &str,
    syntaxes: &SyntaxSet,
    usual: Color32,
) -> Arc<[Span]> {
    let text = line.trim_end_matches('\n');
    if text.len() > LONGEST_LINE {
        return plain(text, usual);
    }
    match highlighter.highlight_line(line, syntaxes) {
        Ok(regions) => spans(&regions, text.len()).into(),
        Err(_) => plain(text, usual),
    }
}

fn plain(line: &str, color: Color32) -> Arc<[Span]> {
    Arc::new([Span {
        start: 0,
        end: line.len() as u32,
        color,
        italic: false,
    }])
}

fn spans(regions: &[(Style, &str)], len: usize) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut at = 0;
    for (style, text) in regions {
        let start = at.min(len) as u32;
        at += text.len();
        let end = at.min(len) as u32;
        if start == end {
            continue;
        }
        let c = style.foreground;
        let span = Span {
            start,
            end,
            color: Color32::from_rgb(c.r, c.g, c.b),
            italic: style.font_style.contains(FontStyle::ITALIC),
        };
        match out.last_mut() {
            Some(last) if last.color == span.color && last.italic == span.italic => {
                last.end = end;
            }
            _ => out.push(span),
        }
    }
    out
}
