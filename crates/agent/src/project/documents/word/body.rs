use std::collections::HashMap;

use common::{Alignment, Line, Look, Piece, Span, Table};
use roxmltree::Node;

use crate::project::documents::word::lists::{Lists, Numbering, has_list, shown_in_a_cell};
use crate::project::documents::word::styles::{Styles, list_of, outline};
use crate::project::documents::word::{child, is, is_on, setting, value};

const DEEPEST: usize = 24;
const MOST_COLUMNS: usize = 60;
const PICTURE: &str = "[Picture]";
const FOR_CODE: [&str; 6] = [
    "cascadia code",
    "cascadia mono",
    "consolas",
    "courier",
    "courier new",
    "menlo",
];

pub struct Body {
    styles: Styles,
    numbering: Numbering,
    links: HashMap<String, String>,
    lists: Lists,
    done: Vec<Piece>,
}

impl Body {
    pub fn new(styles: Styles, numbering: Numbering, links: HashMap<String, String>) -> Self {
        Self {
            styles,
            numbering,
            links,
            lists: Lists::default(),
            done: Vec::new(),
        }
    }

    pub fn finish(mut self) -> Vec<Piece> {
        self.lists.close(&mut self.done);
        self.done
    }

    pub fn blocks(&mut self, of: Node<'_, '_>, depth: usize) {
        if depth > DEEPEST {
            return;
        }
        for node in of.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "p" => {
                    self.paragraph(node);
                    self.boxes(node, depth);
                }
                "tbl" => {
                    self.lists.close(&mut self.done);
                    self.table(node);
                }
                "sdt" | "sdtContent" | "ins" | "customXml" | "moveTo" => {
                    self.blocks(node, depth + 1);
                }
                _ => {}
            }
        }
    }

    fn boxes(&mut self, paragraph: Node<'_, '_>, depth: usize) {
        let outside = |node: &Node<'_, '_>| {
            let mut above = node.ancestors().skip(1).take_while(|n| *n != paragraph);
            !above.any(|n| is(n, "Fallback") || is(n, "txbxContent"))
        };
        let boxes = paragraph.descendants();
        for text in boxes
            .filter(|node| is(*node, "txbxContent"))
            .filter(outside)
        {
            self.blocks(text, depth + 1);
        }
    }

    fn paragraph(&mut self, node: Node<'_, '_>) {
        let line = self.line(node);
        if line.iter().all(|span| span.text.trim().is_empty()) {
            return;
        }
        let about = child(node, "pPr");
        let style = about.and_then(|about| setting(about, "pStyle"));
        let style = style.unwrap_or_default();
        let heading = about
            .and_then(outline)
            .or_else(|| self.styles.heading(style));
        if let Some(level) = heading {
            self.lists.close(&mut self.done);
            self.done.push(Piece::Heading(level, line));
            return;
        }
        let list = about.and_then(list_of).or_else(|| self.styles.list(style));
        if let Some(list) = list.filter(|(id, _)| Lists::is_list(id)) {
            let pieces = vec![Piece::Paragraph(line)];
            self.lists
                .add(&self.numbering, list, pieces, &mut self.done);
            return;
        }
        self.lists.close(&mut self.done);
        let paragraph = Piece::Paragraph(line);
        self.done.push(if self.styles.is_quote(style) {
            Piece::Quote(vec![paragraph])
        } else {
            paragraph
        });
    }

    fn table(&mut self, table: Node<'_, '_>) {
        let rows: Vec<Vec<Line>> = inside(table, "tr").map(|row| self.row(row)).collect();
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        if columns > 0 {
            self.done.push(Piece::Table(Table {
                columns: vec![Alignment::Left; columns],
                rows,
            }));
        }
    }

    fn row(&self, row: Node<'_, '_>) -> Vec<Line> {
        let mut cells = Vec::new();
        for cell in inside(row, "tc") {
            cells.push(self.cell(cell));
            let about = child(cell, "tcPr");
            let wide = about.and_then(|about| setting(about, "gridSpan"));
            let wide = wide
                .and_then(|wide| wide.parse::<usize>().ok())
                .unwrap_or(1);
            let blank = wide.saturating_sub(1).min(MOST_COLUMNS);
            cells.extend(std::iter::repeat_n(Line::new(), blank));
            if cells.len() >= MOST_COLUMNS {
                break;
            }
        }
        cells
    }

    fn cell(&self, cell: Node<'_, '_>) -> Line {
        let mut all = Line::new();
        for paragraph in cell.descendants().filter(|node| is(*node, "p")) {
            let line = self.line(paragraph);
            if line.is_empty() {
                continue;
            }
            let mark = shown_in_a_cell(has_list(child(paragraph, "pPr")));
            let between = if all.is_empty() { "" } else { "\n" };
            put(&mut all, &format!("{between}{mark}"), Look::default());
            for span in line {
                put(&mut all, &span.text, span.look);
            }
        }
        all
    }

    fn line(&self, paragraph: Node<'_, '_>) -> Line {
        let mut line = Line::new();
        self.runs(paragraph, None, &mut line, 0);
        line
    }

    fn runs(&self, of: Node<'_, '_>, link: Option<&str>, line: &mut Line, depth: usize) {
        if depth > DEEPEST {
            return;
        }
        for node in of.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "r" => run(node, link, line),
                "hyperlink" => {
                    let target = value(node, "id").and_then(|id| self.links.get(id));
                    let target = target.map(String::as_str).filter(|to| is_safe(to));
                    self.runs(node, target.or(link), line, depth + 1);
                }
                "ins" | "moveTo" | "smartTag" | "sdt" | "sdtContent" | "fldSimple"
                | "customXml" => self.runs(node, link, line, depth + 1),
                _ => {}
            }
        }
    }
}

fn inside<'a, 'i: 'a>(of: Node<'a, 'i>, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
    let of = of.children().flat_map(|node| {
        let wrapped = is(node, "sdt").then(|| child(node, "sdtContent")).flatten();
        let through = wrapped.into_iter().flat_map(|content| content.children());
        std::iter::once(node).chain(through)
    });
    of.filter(move |node| is(*node, name))
}

fn is_safe(address: &str) -> bool {
    let lower = address.to_ascii_lowercase();
    let known = ["https://", "http://", "mailto:"];
    known.iter().any(|start| lower.starts_with(start))
}

fn run(run: Node<'_, '_>, link: Option<&str>, line: &mut Line) {
    let about = child(run, "rPr");
    if is_on(about, "vanish") {
        return;
    }
    let font = about.and_then(|about| child(about, "rFonts"));
    let font = font.and_then(|font| value(font, "ascii")).unwrap_or("");
    let look = Look {
        bold: is_on(about, "b"),
        italic: is_on(about, "i"),
        struck: is_on(about, "strike") || is_on(about, "dstrike"),
        code: FOR_CODE.contains(&font.to_lowercase().as_str()),
        link: link.map(str::to_owned),
    };
    for node in run.children().filter(Node::is_element) {
        match node.tag_name().name() {
            "t" => put(line, node.text().unwrap_or_default(), look.clone()),
            "tab" => put(line, "\t", look.clone()),
            "br" if matches!(value(node, "type"), Some("page" | "column")) => {}
            "br" | "cr" => put(line, "\n", look.clone()),
            "noBreakHyphen" => put(line, "-", look.clone()),
            "drawing" | "pict" | "AlternateContent" if shows_a_picture(node) => {
                let look = Look {
                    italic: true,
                    ..Look::default()
                };
                put(line, PICTURE, look);
            }
            _ => {}
        }
    }
}

fn shows_a_picture(node: Node<'_, '_>) -> bool {
    let mut all = node.descendants();
    all.any(|node| is(node, "blip") || is(node, "imagedata"))
}

fn put(line: &mut Line, text: &str, look: Look) {
    if text.is_empty() {
        return;
    }
    match line.last_mut() {
        Some(last) if last.look == look => last.text.push_str(text),
        _ => line.push(Span {
            text: text.to_owned(),
            look,
        }),
    }
}
