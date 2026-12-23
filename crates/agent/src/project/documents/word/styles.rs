use std::collections::HashMap;

use roxmltree::{Document, Node};

use crate::project::documents::word::{child, is, setting, value};

const LONGEST_FAMILY: usize = 12;
const DEEPEST_HEADING: u8 = 6;

#[derive(Debug, Clone, Default)]
pub struct Styles {
    known: HashMap<String, Style>,
}

#[derive(Debug, Clone, Default)]
struct Style {
    heading: Option<u8>,
    is_quote: bool,
    list: Option<(String, usize)>,
    based_on: Option<String>,
}

impl Styles {
    pub fn read(text: &str) -> Option<Self> {
        let document = Document::parse(text).ok()?;
        let all = document.root_element().children();
        let known = all.filter(|node| is(*node, "style")).filter_map(|node| {
            let name = setting(node, "name").unwrap_or_default().to_lowercase();
            let about = child(node, "pPr");
            let style = Style {
                heading: heading_named(&name).or_else(|| about.and_then(outline)),
                is_quote: name.ends_with("quote"),
                list: about.and_then(list_of),
                based_on: setting(node, "basedOn").map(str::to_owned),
            };
            Some((value(node, "styleId")?.to_owned(), style))
        });
        Some(Self {
            known: known.collect(),
        })
    }

    fn family<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Style> {
        let first = self.known.get(id);
        std::iter::successors(first, |style| self.known.get(style.based_on.as_deref()?))
            .take(LONGEST_FAMILY)
    }

    pub fn heading(&self, id: &str) -> Option<u8> {
        self.family(id).find_map(|style| style.heading)
    }

    pub fn is_quote(&self, id: &str) -> bool {
        self.family(id).any(|style| style.is_quote)
    }

    pub fn list(&self, id: &str) -> Option<(String, usize)> {
        self.family(id).find_map(|style| style.list.clone())
    }
}

fn heading_named(name: &str) -> Option<u8> {
    match name {
        "title" => Some(1),
        "subtitle" => Some(3),
        _ => {
            let level = name.strip_prefix("heading ")?.parse::<u8>().ok()?;
            Some(level.clamp(1, DEEPEST_HEADING))
        }
    }
}

pub fn outline(about: Node<'_, '_>) -> Option<u8> {
    let level = setting(about, "outlineLvl")?.parse::<u8>().ok()?;
    (level < 9).then(|| (level + 1).min(DEEPEST_HEADING))
}

pub fn list_of(about: Node<'_, '_>) -> Option<(String, usize)> {
    let list = child(about, "numPr")?;
    let level = setting(list, "ilvl").and_then(|level| level.parse().ok());
    Some((setting(list, "numId")?.to_owned(), level.unwrap_or(0)))
}
