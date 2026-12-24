use common::{Look, Span};

use super::*;
use crate::project::documents::as_text;
use crate::project::documents::word::package::pack;

const STYLES: &str = r#"<w:styles xmlns:w="w">
<w:style w:styleId="Titlu1"><w:name w:val="heading 1"/></w:style>
<w:style w:styleId="Mine"><w:name w:val="My own"/><w:basedOn w:val="Titlu1"/></w:style>
<w:style w:styleId="Citat"><w:name w:val="Intense Quote"/></w:style>
<w:style w:styleId="Loop"><w:name w:val="Loop"/><w:basedOn w:val="Loop"/></w:style>
</w:styles>"#;

const NUMBERS: &str = r#"<w:numbering xmlns:w="w">
<w:abstractNum w:abstractNumId="7">
<w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/></w:lvl>
<w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/></w:lvl>
</w:abstractNum>
<w:num w:numId="2"><w:abstractNumId w:val="7"/></w:num>
</w:numbering>"#;

const LINKS: &str = r#"<Relationships>
<Relationship Id="r1" Target="https://example.com/a"/>
<Relationship Id="r2" Target="file:///C:/Windows/calc.exe"/>
</Relationships>"#;

fn word(body: &str) -> Vec<Piece> {
    let text =
        format!(r#"<w:document xmlns:w="w" xmlns:r="r"><w:body>{body}</w:body></w:document>"#);
    let bytes = pack(&[
        ("word/document.xml", &text),
        ("word/styles.xml", STYLES),
        ("word/numbering.xml", NUMBERS),
        ("word/_rels/document.xml.rels", LINKS),
    ]);
    read(&bytes).unwrap()
}

fn styled(style: &str, text: &str) -> String {
    format!(r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
}

fn item(level: usize, text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
    )
}

#[test]
fn headings_are_found_in_any_language() {
    let body = [
        ("Titlu1", "One"),
        ("Mine", "Two"),
        ("Citat", "Said"),
        ("Loop", "Words"),
    ];
    let body: String = body
        .iter()
        .map(|(style, text)| styled(style, text))
        .collect();
    assert_eq!(as_text(&word(&body)), "# One\n\n# Two\n\n> Said\n\nWords");
}

#[test]
fn words_keep_their_look() {
    let pieces = word(
        r#"<w:p><w:r><w:t xml:space="preserve">Hi </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>bold</w:t></w:r><w:r><w:rPr><w:b w:val="0"/><w:rFonts w:ascii="Consolas"/></w:rPr><w:t>x = 1</w:t></w:r><w:del><w:r><w:delText>gone</w:delText></w:r></w:del><w:hyperlink r:id="r1"><w:r><w:t>site</w:t></w:r></w:hyperlink><w:hyperlink r:id="r2"><w:r><w:t>program</w:t></w:r></w:hyperlink></w:p>"#,
    );
    let span = |text: &str, look: Look| Span {
        text: text.into(),
        look,
    };
    let bold = Look {
        bold: true,
        ..Look::default()
    };
    let code = Look {
        code: true,
        ..Look::default()
    };
    let link = Look {
        link: Some("https://example.com/a".into()),
        ..Look::default()
    };
    let line = vec![
        span("Hi ", Look::default()),
        span("bold", bold),
        span("x = 1", code),
        span("site", link),
        span("program", Look::default()),
    ];
    assert_eq!(pieces, [Piece::Paragraph(line)]);
}

#[test]
fn lists_go_deeper_and_go_on_counting() {
    let body = [
        item(0, "one"),
        item(1, "inner"),
        item(0, "two"),
        styled("", "Between"),
        item(0, "three"),
    ];
    let text = as_text(&word(&body.concat()));
    assert_eq!(text, "1. one\n  - inner\n2. two\n\nBetween\n\n3. three");
}

#[test]
fn tables_and_boxes_are_read() {
    let cell = |text: &str| format!("<w:tc><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>");
    let wide = r#"<w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>all</w:t></w:r></w:p></w:tc>"#;
    let boxed = r#"<w:p><w:r><w:AlternateContent><w:Choice><w:txbxContent><w:p><w:r><w:t>In a box</w:t></w:r></w:p></w:txbxContent></w:Choice><w:Fallback><w:txbxContent><w:p><w:r><w:t>In a box</w:t></w:r></w:p></w:txbxContent></w:Fallback></w:AlternateContent></w:r></w:p>"#;
    let body = format!(
        "<w:tbl><w:tr>{}{}</w:tr><w:tr>{wide}</w:tr></w:tbl>{boxed}",
        cell("a"),
        cell("b")
    );
    let text = as_text(&word(&body));
    assert_eq!(text, "| a | b |\n| --- | --- |\n| all |  |\n\nIn a box");
}

#[test]
fn other_files_are_refused() {
    assert_eq!(read(b"just words"), None);
    assert_eq!(read(&pack(&[("a.txt", "words")])), None);
    let bomb = r#"<!DOCTYPE a [<!ENTITY b "b">]><w:document xmlns:w="w"><w:body/></w:document>"#;
    assert_eq!(read(&pack(&[("word/document.xml", bomb)])), None);
}
