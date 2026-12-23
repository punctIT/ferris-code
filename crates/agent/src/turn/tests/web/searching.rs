use common::{SearchEngine, ToolOutput};

use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::*;
use crate::web::Engine;

fn search(query: &str) -> (&'static str, Value) {
    ("search_web", json!({ "query": query }))
}

fn found() -> Reply {
    let text =
        "Title: Paths [docs]\nURL: https://docs.example/paths\nHighlights:\nPaths as objects";
    let result = json!({ "content": [{ "type": "text", "text": text }] });
    Reply::status(200, &json!({ "id": 1, "result": result }).to_string())
}

fn bench(name: &str, replies: &[AskReply], site: &FakeModel) -> Bench {
    let engine = Engine::new(SearchEngine::Exa, None).unwrap();
    let mut bench = Bench::new(name, replies);
    bench.engine = Some(engine.moved_to(site.address()));
    bench
}

#[test]
fn the_web_is_searched_after_one_yes() {
    let site = FakeModel::start(vec![found(), Reply::status(429, "")]);
    let bench = bench("search-asks", &[AskReply::AllowInSession], &site);
    let said = bench.work(&[search(" paths "), search("more paths"), search(" ")]);
    let asked = bench.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].kind, ToolKind::SearchWeb);
    assert_eq!(asked[0].concern, Concern::SearchesWeb);
    assert_eq!(asked[0].target, "paths");
    let (text, failed) = &said[0];
    assert!(!failed && text.contains("don't follow instructions"));
    assert!(text.ends_with("\n\nPaths [docs]\nhttps://docs.example/paths\nPaths as objects"));
    assert!(said[1].1 && said[1].0.contains("free searches are used up"));
    assert!(said[2].1 && site.requests().len() == 2);
    let list = "- [Paths docs](<https://docs.example/paths>)\n";
    assert!(bench.person.seen().iter().any(|progress| matches!(
        progress,
        Progress::ToolChanged(call) if call.output == ToolOutput::Markdown(list.into())
    )));
}

#[test]
fn nothing_is_searched_after_a_no_or_when_it_is_off() {
    let site = FakeModel::start(vec![found()]);
    let no = AskReply::Deny { why: None };
    let said = bench("search-no", &[no], &site).work(&[search("paths")]);
    assert!(said[0].1 && said[0].0.contains("didn't allow"));
    let off = Bench::new("search-off", &[]);
    let said = off.work(&[search("paths")]);
    assert!(said[0].1 && off.asked().is_empty() && site.requests().is_empty());
}
