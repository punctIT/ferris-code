use std::collections::HashMap;

use common::{Item, Piece};
use roxmltree::Document;

use crate::project::documents::word::{child, is, setting, value};

const NO_LIST: &str = "0";
const DEEPEST: usize = 8;

#[derive(Debug, Clone, Default)]
pub struct Numbering {
    lists: HashMap<String, String>,
    levels: HashMap<(String, usize), Level>,
}

#[derive(Debug, Clone, Copy)]
struct Level {
    counts: bool,
    start: u64,
}

impl Numbering {
    pub fn read(text: &str) -> Option<Self> {
        let document = Document::parse(text).ok()?;
        let mut numbering = Self::default();
        for node in document.root_element().children() {
            if is(node, "num") {
                let (id, of) = (value(node, "numId"), setting(node, "abstractNumId"));
                if let (Some(id), Some(of)) = (id, of) {
                    numbering.lists.insert(id.to_owned(), of.to_owned());
                }
            } else if is(node, "abstractNum")
                && let Some(id) = value(node, "abstractNumId")
            {
                for level in node.children().filter(|level| is(*level, "lvl")) {
                    let depth = value(level, "ilvl").and_then(|depth| depth.parse().ok());
                    let how = setting(level, "numFmt").unwrap_or("decimal");
                    let start = setting(level, "start").and_then(|start| start.parse().ok());
                    let about = Level {
                        counts: !matches!(how, "bullet" | "none"),
                        start: start.unwrap_or(1),
                    };
                    let key = (id.to_owned(), depth.unwrap_or(0));
                    numbering.levels.insert(key, about);
                }
            }
        }
        Some(numbering)
    }

    fn level(&self, list: &str, depth: usize) -> Level {
        let of = self.lists.get(list).cloned().unwrap_or_default();
        let known = self.levels.get(&(of, depth)).copied();
        known.unwrap_or(Level {
            counts: false,
            start: 1,
        })
    }
}

struct Open {
    list: String,
    depth: usize,
    first: Option<u64>,
    items: Vec<Item>,
}

#[derive(Default)]
pub struct Lists {
    open: Vec<Open>,
    next: HashMap<(String, usize), u64>,
}

impl Lists {
    pub fn is_list(id: &str) -> bool {
        id != NO_LIST
    }

    pub fn add(
        &mut self,
        numbering: &Numbering,
        (list, depth): (String, usize),
        pieces: Vec<Piece>,
        out: &mut Vec<Piece>,
    ) {
        let depth = depth.min(DEEPEST);
        while let Some(last) = self.open.last() {
            let goes_on = last.depth < depth || (last.depth == depth && last.list == list);
            if goes_on {
                break;
            }
            self.close_one(out);
        }
        let level = numbering.level(&list, depth);
        let key = (list.clone(), depth);
        let number = self.next.get(&key).copied().unwrap_or(level.start);
        self.next.insert(key, number.saturating_add(1));
        self.next
            .retain(|(of, deeper), _| *of != list || *deeper <= depth);
        if self.open.last().is_none_or(|last| last.depth < depth) {
            self.open.push(Open {
                list,
                depth,
                first: level.counts.then_some(number),
                items: Vec::new(),
            });
        }
        if let Some(open) = self.open.last_mut() {
            open.items.push(Item { done: None, pieces });
        }
    }

    fn close_one(&mut self, out: &mut Vec<Piece>) {
        let Some(Open { first, items, .. }) = self.open.pop() else {
            return;
        };
        let list = Piece::List { first, items };
        let above = self.open.last_mut().and_then(|open| open.items.last_mut());
        match above {
            Some(item) => item.pieces.push(list),
            None => out.push(list),
        }
    }

    pub fn close(&mut self, out: &mut Vec<Piece>) {
        while !self.open.is_empty() {
            self.close_one(out);
        }
    }
}

pub fn shown_in_a_cell(is_item: bool) -> &'static str {
    if is_item { "• " } else { "" }
}

pub fn has_list(about: Option<roxmltree::Node<'_, '_>>) -> bool {
    about.is_some_and(|about| child(about, "numPr").is_some())
}
