use crate::tools::tests::*;

#[test]
fn a_file_is_changed_only_after_it_was_read() {
    let p = project("tools-edit");
    let edit = |old: &str, new: &str| {
        let input = json!({ "path": "src/main.rs", "old_text": old, "new_text": new });
        p.change("edit_file", input)
    };
    let refused = edit("Salut", "Hello").unwrap_err();
    assert!(refused.starts_with("Read this file before"));
    assert!(refused.contains("holds now:\n1\tfn main() {\n2\t    println!(\"Salut\");\n3\t}"));
    let done = edit("Salut", "Hello").unwrap();
    assert_eq!(done.content, "Changed src/main.rs: +1 -1 lines.");
    let ToolOutput::Diff(diff) = &done.output else {
        panic!("not a diff");
    };
    assert_eq!((diff.added, diff.removed, diff.lines.len()), (1, 1, 4));
    edit("Hello", "Hi").unwrap();
    assert!(p.text("src/main.rs").contains("println!(\"Hi\");"));

    p._folder
        .write("src/main.rs", "fn main() {}\nfn other() {}\n");
    let refused = edit("main", "start").unwrap_err();
    assert!(
        refused.contains("has changed") && refused.ends_with("1\tfn main() {}\n2\tfn other() {}")
    );
    let twice = edit("fn ", "async fn ").unwrap_err();
    assert!(twice.contains("2 times (lines 1, 2)"));

    assert!(
        edit("missing", "x")
            .unwrap_err()
            .contains("isn't in this file")
    );
    assert!(edit("fn", "fn").is_err() && edit("", "x").is_err());
    let input =
        json!({ "path": "src/main.rs", "old_text": "fn ", "new_text": "async fn ", "all": true });
    p.change("edit_file", input).unwrap();
    let expected = "async fn main() {}\nasync fn other() {}\n";
    assert_eq!(p.text("src/main.rs"), expected);
}

#[test]
fn a_change_that_was_copied_badly_still_finds_its_place() {
    let p = project("tools-nearly");
    p.run("read_file", json!({ "path": "src/main.rs" }));
    let edit = |old: &str, new: &str| {
        let input = json!({ "path": "src/main.rs", "old_text": old, "new_text": new });
        p.change("edit_file", input)
    };
    let done = edit("1\tfn main() {  \n2\tprintln!(\"Salut\");", "x").unwrap_err();
    assert!(done.contains("The closest place:\n1\tfn main() {\n2\t    println!"));
    edit("2\t    println!(\"Salut\");", "    println!(\"Hello\");").unwrap();
    edit("println!(\"Hello\");  ", "println!(\"Hi\");").unwrap();
    let expected = "fn main() {\n    println!(\"Hi\");\n}\n";
    assert_eq!(p.text("src/main.rs"), expected);
}

#[test]
fn a_file_is_created_or_replaced_whole() {
    let p = project("tools-write");
    let write = |path: &str, content: &str| {
        let input = json!({ "path": path, "content": content });
        p.change("write_file", input)
    };
    let done = write("docs/new/a.md", "# One\n").unwrap();
    assert_eq!(done.content, "Created docs/new/a.md: +1 -0 lines.");
    write("docs/new/a.md", "# Two\n").unwrap();
    assert_eq!(p.text("docs/new/a.md"), "# Two\n");
    assert!(write("docs/new/a.md", "# Two\n").is_err());
    let long = "a line\n".repeat(1000);
    p._folder.write("long.txt", &long);
    for _ in 0..2 {
        let refused = write("long.txt", "").unwrap_err();
        assert_eq!(refused, "Read this file before you change it.");
    }
    assert!(write("src/main.rs", "").unwrap_err().contains("Read this"));
    write("src/main.rs", "").unwrap();
    assert!(write("logo.png", "text").is_err());
    assert!(write("src", "text").is_err());
    assert_eq!(p.kit.journal.turns(), [(1, 2)]);
    p.kit.journal.undo(1);
    assert!(!p.boundary.root().join("docs").exists());
}
