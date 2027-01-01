use crate::client::markdown::*;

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
