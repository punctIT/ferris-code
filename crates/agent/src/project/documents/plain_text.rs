use common::{Item, Line, Piece, Table};

pub fn as_text(pieces: &[Piece]) -> String {
    let mut out = String::new();
    write(pieces, "", &mut out);
    out.truncate(out.trim_end().len());
    out
}

fn write(pieces: &[Piece], indent: &str, out: &mut String) {
    for piece in pieces {
        match piece {
            Piece::Paragraph(line) => put(&words(line), indent, out),
            Piece::Heading(level, line) => {
                let marks = "#".repeat(usize::from(*level));
                put(&format!("{marks} {}", words(line)), indent, out);
            }
            Piece::Code { code, .. } => put(&format!("```\n{code}\n```"), indent, out),
            Piece::Quote(inside) => write(inside, &format!("{indent}> "), out),
            Piece::List { first, items } => list(*first, items, indent, out),
            Piece::Table(rows) => table(rows, indent, out),
            Piece::Rule => put("---", indent, out),
        }
        if indent.is_empty() {
            out.push('\n');
        }
    }
}

fn put(text: &str, indent: &str, out: &mut String) {
    for line in text.lines() {
        *out += indent;
        *out += line;
        out.push('\n');
    }
}

fn list(first: Option<u64>, items: &[Item], indent: &str, out: &mut String) {
    let deeper = format!("{indent}  ");
    for (i, item) in items.iter().enumerate() {
        let mark = match first {
            Some(first) => format!("{}. ", first.saturating_add(i as u64)),
            None => "- ".to_owned(),
        };
        let mut inside = String::new();
        write(&item.pieces, &deeper, &mut inside);
        *out += indent;
        *out += &mark;
        *out += inside.trim_start();
    }
}

fn table(table: &Table, indent: &str, out: &mut String) {
    for (i, row) in table.rows.iter().enumerate() {
        let cells: Vec<String> = row
            .iter()
            .map(|cell| words(cell).replace('\n', " / "))
            .collect();
        put(&format!("| {} |", cells.join(" | ")), indent, out);
        if i == 0 {
            put(&format!("|{}", " --- |".repeat(row.len())), indent, out);
        }
    }
}

fn words(line: &Line) -> String {
    let word = |span: &common::Span| match &span.look.link {
        Some(link) if *link != span.text => format!("[{}]({link})", span.text),
        _ => span.text.clone(),
    };
    line.iter().map(word).collect()
}
