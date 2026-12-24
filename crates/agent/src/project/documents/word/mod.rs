mod body;
mod lists;
pub(super) mod package;
mod styles;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use common::Piece;
use roxmltree::{Document, Node};

use crate::project::documents::word::body::Body;
use crate::project::documents::word::lists::Numbering;
use crate::project::documents::word::package::Package;
use crate::project::documents::word::styles::Styles;

const MAIN: &str = "word/document.xml";

pub fn read(bytes: &[u8]) -> Option<Vec<Piece>> {
    let package = Package::open(bytes)?;
    let main = main_part(&package).unwrap_or_else(|| MAIN.to_owned());
    let (folder, name) = main.rsplit_once('/').unwrap_or(("", &main));
    let part = |name: &str| package.read(&format!("{folder}/{name}"));
    let text = package.read(&main)?;
    let document = Document::parse(&text).ok()?;
    let body = child(document.root_element(), "body")?;
    let styles = part("styles.xml").and_then(|text| Styles::read(&text));
    let numbering = part("numbering.xml").and_then(|text| Numbering::read(&text));
    let links = part(&format!("_rels/{name}.rels")).map(|text| relations(&text));
    let mut reading = Body::new(
        styles.unwrap_or_default(),
        numbering.unwrap_or_default(),
        links.unwrap_or_default(),
    );
    reading.blocks(body, 0);
    Some(reading.finish())
}

fn main_part(package: &Package<'_>) -> Option<String> {
    let text = package.read("_rels/.rels")?;
    let document = Document::parse(&text).ok()?;
    let mut all = document.root_element().children();
    let main = all
        .find(|node| value(*node, "Type").is_some_and(|kind| kind.ends_with("/officeDocument")))?;
    Some(value(main, "Target")?.trim_start_matches('/').to_owned())
}

fn relations(text: &str) -> HashMap<String, String> {
    let Ok(document) = Document::parse(text) else {
        return HashMap::new();
    };
    let all = document.root_element().children();
    all.filter_map(|node| {
        let target = value(node, "Target")?;
        Some((value(node, "Id")?.to_owned(), target.to_owned()))
    })
    .collect()
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|child| is(*child, name))
}

fn is(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name
}

fn value<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let mut all = node.attributes();
    all.find(|attribute| attribute.name() == name)
        .map(|attribute| attribute.value())
}

fn setting<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    value(child(node, name)?, "val")
}

fn is_on(node: Option<Node<'_, '_>>, name: &str) -> bool {
    let Some(switch) = node.and_then(|node| child(node, name)) else {
        return false;
    };
    !matches!(value(switch, "val"), Some("0" | "false" | "off" | "none"))
}
