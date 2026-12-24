pub mod inline;
pub mod paths;

use std::sync::Arc;

pub use common::{Alignment, Item, Line, Look, Piece, Span, Table};
use eframe::egui::Context;
use eframe::egui::cache::{ComputerMut, FrameCache};
use pulldown_cmark::{
    self as cmark, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};

#[derive(Default)]
struct Reading;

impl ComputerMut<(&str, &str), Arc<Vec<Piece>>> for Reading {
    fn compute(&mut self, (text, folder): (&str, &str)) -> Arc<Vec<Piece>> {
        Arc::new(parse_in(text, folder))
    }
}

pub fn read(ctx: &Context, text: &str) -> Arc<Vec<Piece>> {
    read_in(ctx, text, "")
}

pub fn read_in(ctx: &Context, text: &str, folder: &str) -> Arc<Vec<Piece>> {
    type Cache = FrameCache<Arc<Vec<Piece>>, Reading>;
    ctx.memory_mut(|m| m.caches.cache::<Cache>().get((text, folder)).clone())
}

#[cfg(test)]
fn parse(text: &str) -> Vec<Piece> {
    parse_in(text, "")
}

fn parse_in(text: &str, folder: &str) -> Vec<Piece> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut builder = Builder {
        folder,
        ..Builder::default()
    };
    for event in Parser::new_ext(text, options) {
        builder.add(event);
    }
    builder.finish()
}

enum Open {
    Quote(Vec<Piece>),
    List(Option<u64>, Vec<Item>),
    Item(Item),
}

#[derive(Default)]
struct Builder<'a> {
    folder: &'a str,
    done: Vec<Piece>,
    open: Vec<Open>,
    line: Line,
    look: Look,
    looks: Vec<Look>,
    code: Option<(String, String)>,
    table: Option<Table>,
}

impl Builder<'_> {
    fn put(&mut self, piece: Piece) {
        for open in self.open.iter_mut().rev() {
            match open {
                Open::Quote(pieces) => return pieces.push(piece),
                Open::Item(item) => return item.pieces.push(piece),
                Open::List(..) => {}
            }
        }
        self.done.push(piece);
    }

    fn write(&mut self, text: &str, look: Look) {
        if let Some((_, code)) = &mut self.code {
            code.push_str(text);
            return;
        }
        match self.line.last_mut() {
            Some(last) if last.look == look => last.text.push_str(text),
            _ => self.line.push(Span {
                text: text.to_owned(),
                look,
            }),
        }
    }

    fn end_line(&mut self) {
        let line = std::mem::take(&mut self.line);
        if line.iter().any(|span| !span.text.trim().is_empty()) {
            self.put(Piece::Paragraph(line));
        }
    }

    fn change_look(&mut self, change: impl FnOnce(&mut Look)) {
        self.looks.push(self.look.clone());
        change(&mut self.look);
    }

    fn add(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.write(&text, self.look.clone()),
            Event::Code(text) => {
                let mut look = self.look.clone();
                look.code = true;
                look.link = look.link.or_else(|| paths::written_as_code(&text));
                self.write(&text, look);
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                let tag = html.trim().to_ascii_lowercase();
                let new_line = matches!(tag.as_str(), "<br>" | "<br/>" | "<br />");
                let text = if new_line { "\n" } else { &*html };
                self.write(text, self.look.clone());
            }
            Event::SoftBreak | Event::HardBreak => self.write("\n", self.look.clone()),
            Event::Rule => self.put(Piece::Rule),
            Event::TaskListMarker(done) => {
                if let Some(Open::Item(item)) = self.open.last_mut() {
                    item.done = Some(done);
                }
            }
            Event::FootnoteReference(_) | Event::InlineMath(_) | Event::DisplayMath(_) => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::CodeBlock(kind) => {
                self.end_line();
                let lang = match &kind {
                    CodeBlockKind::Fenced(info) => language(info),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::BlockQuote(_) => {
                self.end_line();
                self.open.push(Open::Quote(Vec::new()));
            }
            Tag::List(first) => {
                self.end_line();
                self.open.push(Open::List(first, Vec::new()));
            }
            Tag::Item => self.open.push(Open::Item(Item::default())),
            Tag::Table(columns) => {
                self.table = Some(Table {
                    columns: columns.into_iter().map(side).collect(),
                    rows: Vec::new(),
                });
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(table) = &mut self.table {
                    table.rows.push(Vec::new());
                }
            }
            Tag::Strong => self.change_look(|look| look.bold = true),
            Tag::Emphasis => self.change_look(|look| look.italic = true),
            Tag::Strikethrough => self.change_look(|look| look.struck = true),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let folder = self.folder;
                self.change_look(|look| look.link = safe(&dest_url, folder));
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.end_line(),
            TagEnd::Heading(level) => {
                let line = std::mem::take(&mut self.line);
                self.put(Piece::Heading(size(level), line));
            }
            TagEnd::CodeBlock => {
                if let Some((lang, code)) = self.code.take() {
                    let code = code.trim_end_matches('\n').to_owned();
                    self.put(Piece::Code { lang, code });
                }
            }
            TagEnd::Item => {
                self.end_line();
                if let Some(Open::Item(item)) = self.open.pop()
                    && let Some(Open::List(_, items)) = self.open.last_mut()
                {
                    items.push(item);
                }
            }
            TagEnd::List(_) => {
                if let Some(Open::List(first, items)) = self.open.pop() {
                    self.put(Piece::List { first, items });
                }
            }
            TagEnd::BlockQuote(_) => {
                self.end_line();
                if let Some(Open::Quote(pieces)) = self.open.pop() {
                    self.put(Piece::Quote(pieces));
                }
            }
            TagEnd::TableCell => {
                let line = std::mem::take(&mut self.line);
                if let Some(row) = self.table.as_mut().and_then(|t| t.rows.last_mut()) {
                    row.push(line);
                }
            }
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.put(Piece::Table(table));
                }
            }
            TagEnd::Strong
            | TagEnd::Emphasis
            | TagEnd::Strikethrough
            | TagEnd::Link
            | TagEnd::Image => self.look = self.looks.pop().unwrap_or_default(),
            _ => {}
        }
    }

    fn finish(mut self) -> Vec<Piece> {
        self.end_line();
        self.done
    }
}

fn size(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        _ => 4,
    }
}

fn language(info: &str) -> String {
    let end = info.find([' ', ',', '{', ':']).unwrap_or(info.len());
    info[..end].to_owned()
}

fn side(side: cmark::Alignment) -> Alignment {
    match side {
        cmark::Alignment::Right => Alignment::Right,
        cmark::Alignment::Center => Alignment::Center,
        cmark::Alignment::None | cmark::Alignment::Left => Alignment::Left,
    }
}

fn safe(address: &str, folder: &str) -> Option<String> {
    if is_address(address) {
        return Some(address.to_owned());
    }
    paths::linked(address, folder)
}

pub fn is_address(link: &str) -> bool {
    let known = ["https://", "http://", "mailto:"];
    let lower = link.to_ascii_lowercase();
    known.iter().any(|start| lower.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> Span {
        Span {
            text: text.into(),
            look: Look::default(),
        }
    }

    fn words(line: &Line) -> String {
        line.iter().map(|span| span.text.as_str()).collect()
    }

    #[test]
    fn reads_the_look_of_words() {
        let pieces = parse("use `Vec`, **not *any* array**\nor ~~this~~");
        let [Piece::Paragraph(line)] = pieces.as_slice() else {
            panic!("one paragraph: {pieces:?}");
        };
        assert_eq!(words(line), "use Vec, not any array\nor this");
        assert_eq!(line[0], plain("use "));
        assert!(line[1].look.code && !line[1].look.bold);
        let any = line.iter().find(|s| s.text == "any").unwrap();
        assert!(any.look.bold && any.look.italic);
        assert!(line.last().unwrap().look.struck);
    }

    #[test]
    fn lists_hold_other_pieces() {
        let text = "3. first\n\n   ```rust\n   fn a() {}\n   ```\n4. second\n   - [x] inner";
        let pieces = parse(text);
        let [Piece::List { first, items }] = pieces.as_slice() else {
            panic!("one list: {pieces:?}");
        };
        assert_eq!((*first, items.len()), (Some(3), 2));
        let code = Piece::Code {
            lang: "rust".into(),
            code: "fn a() {}".into(),
        };
        assert_eq!(items[0].pieces[1], code);
        let Piece::List { first, items } = &items[1].pieces[1] else {
            panic!("a list inside: {items:?}");
        };
        assert_eq!((*first, items[0].done), (None, Some(true)));
        assert_eq!(items[0].pieces, [Piece::Paragraph(vec![plain("inner")])]);
    }

    #[test]
    fn half_an_answer_can_be_shown() {
        let whole = "# Title\n\nText **bold**\n\n| a | b |\n|---|--:|\n| 1 | `2` |\n\n> q\n\n```py\nx = 1\n```\n";
        for end in (0..=whole.len()).filter(|&end| whole.is_char_boundary(end)) {
            parse(&whole[..end]);
        }
        let pieces = parse(whole);
        assert_eq!(pieces.len(), 5);
        let Piece::Table(table) = &pieces[2] else {
            panic!("a table: {pieces:?}");
        };
        assert_eq!(table.columns, [Alignment::Left, Alignment::Right]);
        assert_eq!(table.rows.len(), 2);
        assert_eq!(words(&table.rows[1][1]), "2");
        let open = parse("```rust\nlet x");
        assert!(matches!(&open[0], Piece::Code { code, .. } if code == "let x"));
    }

    #[test]
    fn only_web_mail_and_file_links_can_be_opened() {
        let link = |text: &str| {
            let pieces = parse(text);
            let Piece::Paragraph(line) = &pieces[0] else {
                panic!("a paragraph");
            };
            line[0].look.link.clone()
        };
        let address = "https://www.rust-lang.org";
        assert_eq!(link(&format!("[a]({address})")).as_deref(), Some(address));
        assert_eq!(link("[a](file:///C:/Windows/System32/calc.exe)"), None);
        assert_eq!(link("[a](javascript:alert)"), None);
        assert_eq!(link("[a](out/a.pdf)").as_deref(), Some("out/a.pdf"));
        assert_eq!(link("`out/a.pdf`").as_deref(), Some("out/a.pdf"));
        assert_eq!(link("`list.len`"), None);
    }

    #[test]
    fn unknown_tags_are_shown_as_written() {
        let pieces = parse("Use Vec<T> or <b>\n\n<div>\nhi\n</div>");
        let shown: Vec<String> = pieces
            .iter()
            .map(|piece| match piece {
                Piece::Paragraph(line) => words(line),
                other => panic!("a paragraph: {other:?}"),
            })
            .collect();
        assert_eq!(shown[0], "Use Vec<T> or <b>");
        assert_eq!(shown[1].trim_end(), "<div>\nhi\n</div>");
    }
}
