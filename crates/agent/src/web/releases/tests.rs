use serde_json::json;

use super::*;
use crate::fake::{FakeModel, Reply};

fn look(reply: Reply) -> (Result<Option<Release>, String>, FakeModel) {
    let github = FakeModel::start(vec![reply]);
    let site = ReleaseSite::at(format!("{}/latest", github.address()));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    (runtime.block_on(site.latest()), github)
}

fn release(tag: &str, page: &str, notes: &str) -> String {
    json!({ "tag_name": tag, "html_url": page, "body": notes }).to_string()
}

#[test]
fn the_newest_release_is_read_and_nothing_personal_is_sent() {
    let page = format!("{PAGES}/tag/v0.2.0");
    let body = release("v0.2.0", &page, " - Themes\r\n- A crab ");
    let (found, github) = look(Reply::status(200, &body));
    let expected = Release {
        version: "0.2.0".into(),
        notes: "- Themes\r\n- A crab".into(),
        page,
    };
    assert_eq!(found, Ok(Some(expected)));
    let asked = &github.requests()[0];
    assert_eq!(asked.path, "/latest");
    assert_eq!(asked.header("user-agent"), Some("ferris-code"));
    assert!(asked.body.is_empty());
}

#[test]
fn a_page_somewhere_else_is_never_opened() {
    for odd in [
        "",
        "https://example.com/v9",
        "file:///C:/a.exe",
        "https://github.com/punctIT/ferris-code/releases-of-others/x",
    ] {
        let found = read(release("9.0.0", odd, "").as_bytes()).unwrap();
        assert_eq!(found.unwrap().page, PAGES, "{odd}");
    }
}

#[test]
fn no_release_yet_is_not_a_problem() {
    assert_eq!(look(Reply::status(404, "{}")).0, Ok(None));
    let test_build = json!({ "tag_name": "v3.0.0", "prerelease": true }).to_string();
    assert_eq!(read(test_build.as_bytes()), Ok(None));
}

#[test]
fn an_answer_that_makes_no_sense_is_told_plainly() {
    for (reply, words) in [
        (Reply::status(200, "<html>"), "can't be used"),
        (Reply::status(403, "{}"), "fewer questions"),
        (Reply::status(500, "{}"), "(500)"),
    ] {
        let problem = look(reply).0.unwrap_err();
        assert!(problem.contains(words), "{problem}");
    }
}

#[test]
fn long_notes_are_cut_at_the_end_of_a_line() {
    let notes = "- one more măr\n".repeat(1_000);
    let kept = shortened(&notes);
    assert!(kept.len() <= LONGEST_NOTES + 10);
    assert!(kept.ends_with("- one more măr\n\n…"));
}
