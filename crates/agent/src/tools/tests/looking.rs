use crate::tools::tests::*;

#[test]
fn a_folder_lists_what_is_in_it() {
    let p = project("tools-list");
    let all = p.run("list_files", json!({}));
    let expected =
        ".env\n.github/\n.gitignore\nlogo.png\nsrc/\n[Also there, but ignored by git: target/]";
    assert_eq!(all.content, expected);
    let ignored = p.run("list_files", json!({ "path": "target" }));
    assert_eq!(ignored.content, "target/debug/");
    let rust = p.run("list_files", json!({ "pattern": "*.rs" }));
    assert_eq!(rust.content, "src/deep/lib.rs\nsrc/main.rs");
    assert_eq!(rust.note.as_deref(), Some("2 results"));
    let inside = p.run("list_files", json!({ "path": "src", "pattern": "**/*.rs" }));
    assert_eq!(inside.content, rust.content);
    assert_eq!(
        p.run("list_files", json!({ "pattern": "*.py" })).output,
        ToolOutput::None
    );
    assert!(p.run("list_files", json!({ "path": "gone" })).failed);
    assert!(
        p.run("list_files", json!({ "path": "logo.png" }))
            .content
            .contains("read_file")
    );
}

#[test]
fn a_folder_is_named_at_a_glance() {
    let p = project("tools-glance");
    let names = ".github/, src/, .env, .gitignore, logo.png";
    assert_eq!(at_a_glance(&p.boundary), names);
    let folder = TestFolder::new("tools-glance-2");
    let boundary = Boundary::new(folder.path()).unwrap();
    assert_eq!(at_a_glance(&boundary), "nothing yet");
    for i in 100..160 {
        folder.write(&format!("page-{i}.md"), "");
    }
    folder.write("zoo/a.txt", "");
    let long = at_a_glance(&boundary);
    assert!(long.starts_with("zoo/, page-100.md, ") && long.ends_with("page-138.md and 21 more"));
}

#[test]
fn a_search_shows_the_file_and_the_line() {
    let p = project("tools-search");
    let any_case = p.run("search", json!({ "pattern": "fn main" }));
    let expected = "src/deep/lib.rs\n1: pub fn Main() {}\nsrc/main.rs\n1: fn main() {\n[";
    assert!(any_case.content.starts_with(expected));
    assert_eq!(any_case.note.as_deref(), Some("2 matches in 2 files"));
    let shown = [
        "src/deep/lib.rs:1: pub fn Main() {}",
        "src/main.rs:1: fn main() {",
    ];
    assert_eq!(
        any_case.output,
        ToolOutput::Text(shown.map(str::to_owned).into())
    );
    let exact = p.run("search", json!({ "pattern": "Main", "path": "src" }));
    assert_eq!(exact.content, "src/deep/lib.rs\n1: pub fn Main() {}");
    let broken = p.run("search", json!({ "pattern": "println!(" }));
    assert!(broken.content.starts_with("src/main.rs\n2: println!"));
    let one = p.run(
        "search",
        json!({ "pattern": "salut", "path": "src/main.rs" }),
    );
    assert_eq!(one.note.as_deref(), Some("1 match in 1 file"));
    let none = p.run("search", json!({ "pattern": "nowhere" }));
    assert!(none.content.starts_with("Nothing was found."));
}

#[test]
fn a_search_can_show_what_is_around() {
    let mut p = project("tools-around");
    let text: String = (1..=30).map(|i| format!("  line {i}\n")).collect();
    p._folder.write("notes.txt", &text);
    let look = |p: &Project, pattern: &str, around: usize| {
        let input = json!({ "pattern": pattern, "path": "notes.txt", "around": around });
        p.run("search", input)
    };
    let found = look(&p, "line (1|3|20)$", 1);
    let expected = "notes.txt\n1:   line 1\n2-   line 2\n3:   line 3\n4-   line 4\n\
                    19-   line 19\n20:   line 20\n21-   line 21";
    assert_eq!(found.content, expected);
    assert_eq!(found.note.as_deref(), Some("3 matches in 1 file"));
    let shown = ["1: line 1", "3: line 3", "20: line 20"].map(|line| format!("notes.txt:{line}"));
    assert_eq!(found.output, ToolOutput::Text(shown.into()));
    p.most_bytes = 100;
    let found = look(&p, "line", 2);
    assert!(found.content.len() < 200 && found.content.contains("There may be more"));
}

#[test]
fn a_search_never_quotes_secrets_or_ignored_files() {
    let p = project("tools-secrets");
    let found = p.run("search", json!({ "pattern": "main" }));
    assert!(!found.content.contains("MAIN_KEY") && !found.content.contains("target/"));
    assert!(!found.content.contains("HEAD") && !found.content.contains("logo.png"));
    assert!(found.content.contains(".github/ci.yml\n1: "));
    assert!(
        found
            .content
            .ends_with("[1 file that may hold secrets was left out]")
    );
}

#[test]
fn a_long_search_says_there_is_more() {
    let folder = TestFolder::new("tools-long-search");
    folder.write("a.txt", &"the same line\n".repeat(5000));
    let mut p = project("tools-long-search-2");
    p.boundary = Boundary::new(folder.path()).unwrap();
    let found = p.run("search", json!({ "pattern": "same" }));
    assert!(found.content.len() < 4200 && found.content.contains("There may be more"));
    assert!(found.note.unwrap().contains("+ matches in 1 file"));
}

#[test]
fn a_long_file_is_read_in_parts() {
    let folder = TestFolder::new("tools-read");
    let text: String = (1..=900).map(|i| format!("line {i}\r\n")).collect();
    folder.write("long.txt", &format!("\u{feff}{text}"));
    folder.write("empty.txt", "");
    folder.write("binary.bin", "a\0b");
    let mut p = project("tools-read-2");
    p.boundary = Boundary::new(folder.path()).unwrap();

    let first = p.run("read_file", json!({ "path": "long.txt" }));
    assert!(first.content.starts_with("1\tline 1\n2\tline 2\n"));
    assert!(first.content.len() < 4200);
    let (_, rest) = first.content.rsplit_once("go on with from_line ").unwrap();
    let next: usize = rest.trim_end_matches(']').parse().unwrap();
    let more = p.run(
        "read_file",
        json!({ "path": "long.txt", "from_line": next, "lines": 2 }),
    );
    assert!(more.content.starts_with(&format!("{next}\tline {next}\n")));
    let note = format!("lines {next}–{} of 900", next + 1);
    assert_eq!(more.note, Some(note));
    let end = p.run("read_file", json!({ "path": "long.txt", "from_line": 900 }));
    assert_eq!(end.content, "900\tline 900");

    let why = |input: Value| p.run("read_file", input).content;
    assert!(why(json!({ "path": "long.txt", "from_line": 901 })).contains("only 900 lines"));
    assert!(why(json!({ "path": "gone.txt" })).contains("doesn't exist"));
    assert!(why(json!({ "path": "binary.bin" })).contains("not a text file"));
    assert!(why(json!({ "path": "." })).contains("list_files"));
    assert_eq!(why(json!({ "path": "empty.txt" })), "[The file is empty]");
}

#[test]
fn work_nobody_waits_for_stops() {
    let mut p = project("tools-stop");
    p.held = Arc::new(());
    let stopped = p.run("search", json!({ "pattern": "main" }));
    assert!(stopped.failed && stopped.content == "Stopped.");
}
