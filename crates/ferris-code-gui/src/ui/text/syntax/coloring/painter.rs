use std::sync::{Arc, LazyLock};

use eframe::egui::Color32;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, HighlightState, Style, Theme};
use syntect::parsing::{ParseState, SyntaxReference, SyntaxSet};

use crate::ui::text::syntax::coloring::{Lines, Order};
use crate::ui::text::syntax::colors::build_theme;
use crate::ui::text::syntax::{Span, languages};
use crate::ui::theme;

static DARK: LazyLock<Theme> = LazyLock::new(|| build_theme(&theme::DARK));
static LIGHT: LazyLock<Theme> = LazyLock::new(|| build_theme(&theme::LIGHT));
const MOST_BYTES: usize = 2 << 20;
const LONGEST_LINE: usize = 4_000;
const TEXTS_THAT_GROW: usize = 4;

#[derive(Default)]
pub(super) struct Painter {
    syntaxes: Option<SyntaxSet>,
    growing: Vec<Growing>,
}

struct Growing {
    key: u64,
    lang: String,
    is_light: bool,
    whole_lines: String,
    colored: Vec<Arc<[Span]>>,
    state: (HighlightState, ParseState),
}

impl Painter {
    pub(super) fn is_rested(&self) -> bool {
        self.syntaxes.is_none()
    }

    pub(super) fn color(&mut self, order: &Order) -> (Lines, Option<u64>) {
        let plain = || {
            order
                .text
                .split('\n')
                .map(|line| plain(line, order.is_light))
        };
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
            (Growing::new(order, syntax), None)
        };
        let lines = text.go_on(whole_lines, last, syntaxes);
        text.key = order.key;
        self.growing.truncate(TEXTS_THAT_GROW - 1);
        self.growing.insert(0, text);
        (lines, older)
    }
}

impl Growing {
    fn new(order: &Order, syntax: &SyntaxReference) -> Self {
        let state = HighlightLines::new(syntax, theme_of(order.is_light)).state();
        Self {
            key: order.key,
            lang: order.lang.clone(),
            is_light: order.is_light,
            whole_lines: String::new(),
            colored: Vec::new(),
            state,
        }
    }

    fn grew_into(&self, order: &Order) -> bool {
        !self.whole_lines.is_empty()
            && self.is_light == order.is_light
            && self.lang == order.lang
            && order.text.starts_with(&self.whole_lines)
    }

    fn go_on(&mut self, whole_lines: &str, last: &str, syntaxes: &SyntaxSet) -> Lines {
        let is_light = self.is_light;
        let theme = theme_of(is_light);
        let (highlight, parse) = self.state.clone();
        let mut highlighter = HighlightLines::from_state(theme, highlight, parse);
        for line in whole_lines[self.whole_lines.len()..].split_inclusive('\n') {
            let colored = color(&mut highlighter, line, syntaxes, is_light);
            self.colored.push(colored);
        }
        let known = self.whole_lines.len();
        self.whole_lines.push_str(&whole_lines[known..]);
        self.state = highlighter.state();
        let (highlight, parse) = self.state.clone();
        let mut highlighter = HighlightLines::from_state(theme, highlight, parse);
        let last = color(&mut highlighter, &format!("{last}\n"), syntaxes, is_light);
        Arc::new(self.colored.iter().cloned().chain([last]).collect())
    }
}

fn theme_of(is_light: bool) -> &'static Theme {
    if is_light { &LIGHT } else { &DARK }
}

fn color(
    highlighter: &mut HighlightLines<'_>,
    line: &str,
    syntaxes: &SyntaxSet,
    is_light: bool,
) -> Arc<[Span]> {
    let text = line.trim_end_matches('\n');
    if text.len() > LONGEST_LINE {
        return plain(text, is_light);
    }
    match highlighter.highlight_line(line, syntaxes) {
        Ok(regions) => spans(&regions, text.len()).into(),
        Err(_) => plain(text, is_light),
    }
}

fn plain(line: &str, is_light: bool) -> Arc<[Span]> {
    let palette = if is_light {
        &theme::LIGHT
    } else {
        &theme::DARK
    };
    Arc::new([Span {
        start: 0,
        end: line.len() as u32,
        color: palette.code_text,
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
