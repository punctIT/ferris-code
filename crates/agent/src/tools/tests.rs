use std::sync::Arc;

use common::ToolOutput;
use serde_json::{Value, json};

use super::*;
use crate::fake::TestFolder;
use crate::files::TextFile;

struct Project {
    kit: Kit,
    _folder: TestFolder,
    boundary: Boundary,
    held: Arc<()>,
    wanted: Wanted,
    most_bytes: usize,
}

fn project(name: &str) -> Project {
    let folder = TestFolder::new(name);
    folder.write("src/main.rs", "fn main() {\n    println!(\"Salut\");\n}\n");
    folder.write("src/deep/lib.rs", "pub fn Main() {}\n");
    folder.write("target/debug/main.rs", "fn main() {}\n");
    folder.write(".gitignore", "target\n");
    folder.write(".github/ci.yml", "run: main\n");
    folder.write(".git/HEAD", "ref: main\n");
    folder.write(".env", "MAIN_KEY=main\n");
    folder.write("logo.png", "main\0main\n");
    let boundary = Boundary::new(folder.path()).unwrap();
    let (held, wanted) = Wanted::new();
    Project {
        kit: Kit::default(),
        _folder: folder,
        boundary,
        held,
        wanted,
        most_bytes: 4000,
    }
}

impl Project {
    fn change(&self, name: &str, input: Value) -> Result<Report, String> {
        let call = Call {
            id: "1".into(),
            name: name.into(),
            arguments: input.to_string(),
        };
        let Ok(Action::Change(change)) = Action::read(&call) else {
            panic!("{name} changes files");
        };
        let place = self.boundary.locate(change.path()).unwrap();
        let shown = self.boundary.show(&place.path);
        let prepared = change.prepare(&place.path, &shown, &self.kit)?;
        Ok(prepared.apply(1, &self.kit))
    }

    fn text(&self, name: &str) -> String {
        let path = self.boundary.root().join(name);
        TextFile::read(&path).unwrap().unwrap().text
    }

    fn run(&self, name: &str, input: Value) -> Report {
        let call = Call {
            id: "1".into(),
            name: name.into(),
            arguments: input.to_string(),
        };
        let Ok(Action::Look(look)) = Action::read(&call) else {
            panic!("{name} only looks");
        };
        let place = self.boundary.locate(look.path()).unwrap();
        look.run(&Scene {
            boundary: &self.boundary,
            path: &place.path,
            seen: &self.kit.seen,
            most_bytes: self.most_bytes,
            wanted: self.wanted.clone(),
        })
    }
}

#[test]
fn a_folder_lists_what_is_in_it() {
    let p = project("tools-list");
    let all = p.run("list_files", json!({}));
    assert_eq!(all.content, ".env\n.github/\n.gitignore\nlogo.png\nsrc/");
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
fn a_search_shows_the_file_and_the_line() {
    let p = project("tools-search");
    let any_case = p.run("search", json!({ "pattern": "fn main" }));
    let expected = "src/deep/lib.rs:1: pub fn Main() {}\nsrc/main.rs:1: fn main() {\n[";
    assert!(any_case.content.starts_with(expected));
    assert_eq!(any_case.note.as_deref(), Some("2 matches in 2 files"));
    let exact = p.run("search", json!({ "pattern": "Main", "path": "src" }));
    assert_eq!(exact.content, "src/deep/lib.rs:1: pub fn Main() {}");
    let broken = p.run("search", json!({ "pattern": "println!(" }));
    assert!(broken.content.starts_with("src/main.rs:2: println!"));
    let one = p.run(
        "search",
        json!({ "pattern": "salut", "path": "src/main.rs" }),
    );
    assert_eq!(one.note.as_deref(), Some("1 match in 1 file"));
    let none = p.run("search", json!({ "pattern": "nowhere" }));
    assert!(none.content.starts_with("Nothing was found."));
}

#[test]
fn a_search_never_quotes_secrets_or_ignored_files() {
    let p = project("tools-secrets");
    let found = p.run("search", json!({ "pattern": "main" }));
    assert!(!found.content.contains("MAIN_KEY") && !found.content.contains("target/"));
    assert!(!found.content.contains("HEAD") && !found.content.contains("logo.png"));
    assert!(found.content.contains(".github/ci.yml:1"));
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

fn call(name: &str, arguments: &str) -> Call {
    Call {
        id: "1".into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}

#[test]
fn a_wrong_call_is_explained() {
    let why = |name, arguments| Action::read(&call(name, arguments)).unwrap_err();
    assert_eq!(why("rm", "{}"), "There is no tool named rm.");
    assert!(why("read_file", "{\"path\":").contains("JSON object"));
    assert!(why("read_file", "{}").contains("missing field `path`"));
    assert!(why("ask_user", r#"{"question":" "}"#).contains("question"));
    assert!(why("update_tasks", r#"{"tasks":[]}"#).contains("no steps"));
}

#[test]
fn missing_choices_may_be_null() {
    let search = r#"{"pattern":"fn main","path":null,"files":null}"#;
    let Ok(Action::Look(look)) = Action::read(&call("search", search)) else {
        panic!("it is a search");
    };
    assert_eq!((look.kind(), look.path()), (ToolKind::Search, ""));
    assert_eq!(look.target("."), "fn main");
    assert_eq!(look.target("src"), "fn main in src");
}

#[test]
fn the_tools_leave_room_for_the_talk() {
    let boundary = Boundary::new(&std::env::temp_dir()).unwrap();
    let toolbox = Toolbox::new(boundary, Arc::default(), Kit::default(), 1);
    let toolbox = toolbox.leading(Crew::default());
    let size: usize = toolbox
        .specs()
        .iter()
        .map(|t| t.name.len() + t.description.len() + t.parameters.to_string().len())
        .sum();
    assert!(size < 4200, "{size} bytes");
    assert_eq!(most_bytes(8000), 4000);
    assert_eq!(most_bytes(200_000), MOST);
}

#[test]
fn a_file_is_changed_only_after_it_was_read() {
    let p = project("tools-edit");
    let edit = |old: &str, new: &str| {
        let input = json!({ "path": "src/main.rs", "old_text": old, "new_text": new });
        p.change("edit_file", input)
    };
    assert!(edit("Salut", "Hello").unwrap_err().contains("Read this"));
    p.run("read_file", json!({ "path": "src/main.rs" }));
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
    assert!(edit("main", "start").unwrap_err().contains("has changed"));
    p.run("read_file", json!({ "path": "src/main.rs" }));
    assert!(edit("fn ", "async fn ").unwrap_err().contains("2 times"));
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
    assert!(write("src/main.rs", "").unwrap_err().contains("Read this"));
    assert!(write("logo.png", "text").is_err());
    assert!(write("src", "text").is_err());
    assert_eq!(p.kit.journal.turns(), [(1, 1)]);
    p.kit.journal.undo(1);
    assert!(!p.boundary.root().join("docs").exists());
}

#[test]
fn plan_mode_has_only_tools_that_look() {
    let p = project("tools-plan");
    let toolbox = Toolbox::new(p.boundary.clone(), Arc::default(), p.kit.clone(), 1);
    let toolbox = toolbox.leading(Crew::default());
    let names = || -> Vec<String> {
        let specs = toolbox.specs();
        specs.iter().map(|s| s.name.to_string()).collect()
    };
    let looking = [
        "list_files",
        "search",
        "read_file",
        "read_web_page",
        "show_page",
        "update_tasks",
        "ask_user",
    ];
    assert_eq!(names()[..7], looking);
    let changing = ["edit_file", "write_file", "run_command", "check_command"];
    assert_eq!(names()[7..11], changing);
    assert_eq!(names()[11..], ["spawn_agent"]);
    p.kit.permissions.set_mode(common::PermissionMode::Plan);
    assert_eq!(names()[..7], looking);
    assert_eq!(names()[7..], ["propose_plan", "spawn_agent"]);
    let kinds = toolbox.specs()[8].parameters["properties"]["kind"]["enum"].clone();
    assert_eq!(kinds, json!(["explore"]));
}
