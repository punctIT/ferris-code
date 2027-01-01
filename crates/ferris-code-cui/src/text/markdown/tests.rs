use crate::desk::Action;
use crate::text::markdown::read;
use crate::text::width::width_of;

fn shown(text: &str, width: usize) -> Vec<String> {
    let rows = read(text, width).rows;
    rows.iter()
        .map(|row| row.text().trim_end().to_owned())
        .collect()
}

#[test]
fn an_answer_is_laid_out_in_rows() {
    let text = "# Plan\n\nRead **both** files:\n\n1. `a.rs`\n2. b\n   - inner\n\n> careful";
    assert_eq!(
        shown(text, 40),
        [
            "Plan",
            "",
            "Read both files:",
            "",
            "1. a.rs",
            "2. b",
            "   • inner",
            "",
            "▎ careful",
        ]
    );
}

#[test]
fn a_table_takes_only_the_room_it_has() {
    let text = "| Name | What it does |\n|---|--:|\n| crab | walks sideways all day |";
    assert_eq!(
        shown(text, 80),
        [
            "╭──────┬────────────────────────╮",
            "│ Name │           What it does │",
            "├──────┼────────────────────────┤",
            "│ crab │ walks sideways all day │",
            "╰──────┴────────────────────────╯",
        ]
    );
    let narrow = shown(text, 24);
    assert!(narrow.iter().all(|row| width_of(row) <= 24), "{narrow:?}");
}

#[test]
fn code_keeps_its_lines_and_can_be_copied() {
    let page = read("```rust\nfn main() {}\n\tlet a = 1;\n```", 30);
    let rows: Vec<String> = page.rows.iter().map(|row| row.text()).collect();
    assert!(rows[0].starts_with("  rust") && rows[0].ends_with("copy "));
    assert_eq!(rows[1].trim_end(), "  fn main() {}");
    assert_eq!(rows[2].trim_end(), "      let a = 1;");
    let copy = page.rows[0].act_at(27).map(|act| (**act).clone());
    let code = "fn main() {}\n\tlet a = 1;".to_owned();
    assert_eq!(copy, Some(Action::Copy(code)));
    assert_eq!(page.rows[0].act_at(3), None);
}

#[test]
fn a_link_opens_what_it_names() {
    let rows = read("see [the book](https://example.com) now", 60).rows;
    let link = Action::OpenLink("https://example.com".into());
    assert_eq!(rows[0].act_at(6).map(|act| (**act).clone()), Some(link));
    assert_eq!(rows[0].act_at(0), None);
}
