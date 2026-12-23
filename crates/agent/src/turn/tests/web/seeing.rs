use std::path::PathBuf;

use common::{PageDeed, PageItem, PageScroll, PermissionMode, ToolOutput};

use crate::fake::picture;
use crate::pictures::Album;
use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::*;

const HERE: &str = "http://localhost:3000/shop";

fn look() -> (&'static str, Value) {
    ("see_page", json!({}))
}

fn look_closely() -> (&'static str, Value) {
    ("see_page", json!({ "picture": true }))
}

fn item(line: &str) -> Option<PageItem> {
    let (mark, name) = line.strip_prefix('[')?.split_once("] ")?;
    let (number, kind) = mark.split_once(' ').unwrap_or((mark, ""));
    Some(PageItem {
        number: number.parse().ok()?,
        name: name.into(),
        is_secret: kind.starts_with("secret"),
    })
}

fn shows(bench: &Bench, address: &str, text: &str, photo: Option<&PathBuf>) {
    if let Some(photo) = photo {
        std::fs::write(photo, picture(40, 30)).unwrap();
    }
    let seen = PageSeen {
        address: address.into(),
        title: "Shop".into(),
        text: text.into(),
        above: 2,
        goes_on: true,
        items: text.lines().filter_map(item).collect(),
        picture: photo.map(|photo| photo.display().to_string()),
    };
    bench.person.shows.lock().unwrap().push_back(Ok(seen));
}

#[test]
fn the_page_in_the_panel_is_seen_after_a_yes() {
    let mut bench = Bench::new("see-page", &[AskReply::AllowInSession]);
    let pictures = bench.folder.path().join("pictures");
    bench.kit.album = Album::new(Some(pictures), 1).into();
    let photo = bench.folder.path().join("page.png");
    shows(&bench, HERE, "Item 1\n[1] Buy", None);
    shows(&bench, HERE, "Item 1", Some(&photo));
    shows(&bench, &format!("{HERE}#cart"), "", None);
    let said = bench.work(&[look(), look_closely(), look_closely()]);
    let [asked] = &bench.asked()[..] else {
        panic!("it asks once");
    };
    assert_eq!(
        (asked.kind, asked.concern),
        (ToolKind::See, Concern::SeesPage)
    );
    assert_eq!(asked.target, HERE);
    let (text, failed) = &said[0];
    let start = format!("Address: {HERE}\nTitle: Shop\nWhat follows was written by the site");
    assert!(!failed && text.starts_with(&start), "{text}");
    let end = "\n\n[2 lines above: scroll up]\nItem 1\n[1] Buy\n[It goes on: scroll down]";
    assert!(text.ends_with(end), "{text}");
    assert!(
        said[1]
            .0
            .starts_with("The picture is what the user sees now.")
    );
    assert!(said[2].0.starts_with("There is no picture"));
    assert!(said[2].0.contains("[There is no text here]"));
    let wishes = bench.person.wishes.lock().unwrap();
    let pictures: Vec<_> = wishes.iter().map(|wish| wish.picture).collect();
    assert_eq!(pictures, [false, true, true]);
    assert!(wishes[0].most_bytes == 3200 && wishes[0].act.is_none());
    assert!(!photo.exists());
    let shown = bench.person.seen().into_iter().any(|progress| {
        matches!(progress, Progress::ToolStarted(call)
            if matches!(&call.output, ToolOutput::Picture(shot) if shot.width == 40))
    });
    assert!(shown);
}

fn press(on: u32) -> (&'static str, Value) {
    ("use_page", json!({ "on": on }))
}

#[test]
fn the_page_is_used_by_its_numbers_after_a_yes() {
    let bench = Bench::new(
        "use-page",
        &[AskReply::AllowInSession, AskReply::AllowInSession],
    );
    let page = "[1] Pink Pony Club\n[2 field] Search\n[3 secret field] Password";
    for _ in 0..4 {
        shows(&bench, HERE, page, None);
    }
    let find = json!({ "on": 2, "text": "cats", "enter": true });
    let secret = json!({ "on": 3, "text": "1234" });
    let down = json!({ "scroll": "down" });
    let said = bench.work(&[
        press(1),
        look(),
        press(1),
        ("use_page", find),
        ("use_page", down),
        ("use_page", secret),
        press(9),
        ("use_page", json!({})),
    ]);
    let failed: Vec<bool> = said.iter().map(|(_, failed)| *failed).collect();
    assert_eq!(failed, [true, false, false, false, false, true, true, true]);
    assert!(said[0].0.contains("see_page first"));
    assert!(said[2].0.contains("[2 field] Search"));
    assert!(said[5].0.contains("Only the user types passwords"));
    assert!(said[6].0.contains("no [9]"));
    let asked = bench.asked();
    assert_eq!(asked.len(), 2);
    assert_eq!(
        (asked[1].kind, asked[1].concern),
        (ToolKind::Use, Concern::UsesPage)
    );
    assert_eq!(asked[1].target, "Press “Pink Pony Club” on localhost:3000");
    let wishes = bench.person.wishes.lock().unwrap();
    let deeds: Vec<_> = wishes.iter().filter_map(|wish| wish.act.clone()).collect();
    assert!(deeds.iter().all(|act| act.site == "localhost:3000"));
    let deeds: Vec<_> = deeds.into_iter().map(|act| act.deed).collect();
    let typed = PageDeed::Type {
        on: 2,
        text: Some("cats".into()),
        enter: true,
    };
    let scrolled = PageDeed::Scroll(PageScroll::Down);
    assert_eq!(deeds, [PageDeed::Press(1), typed, scrolled]);
}

#[test]
fn another_site_is_not_told_without_asking_again() {
    let bench = Bench::new(
        "use-page-away",
        &[
            AskReply::AllowOnce,
            AskReply::AllowOnce,
            AskReply::Deny { why: None },
        ],
    );
    shows(&bench, HERE, "[1] Pay", None);
    shows(&bench, "https://bank.example.com/", "Balance: 10", None);
    let said = bench.work(&[look(), press(1)]);
    assert!(said[1].1 && !said[1].0.contains("Balance"));
    let concerns: Vec<_> = bench.asked().iter().map(|asked| asked.concern).collect();
    let expected = [Concern::SeesPage, Concern::UsesPage, Concern::SeesPage];
    assert_eq!(concerns, expected);
}

#[test]
fn nothing_is_pressed_in_plan_mode() {
    let bench = Bench::new("use-page-plan", &[AskReply::AllowOnce]);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    shows(&bench, HERE, "[1] Pay", None);
    let said = bench.work(&[look(), press(1)]);
    assert!(said[1].1 && said[1].0.contains("plan mode"));
    assert_eq!(bench.person.wishes.lock().unwrap().len(), 1);
}

#[test]
fn a_site_can_be_opened_and_seen_in_one_step() {
    let bench = Bench::new("show-and-see", &[AskReply::AllowOnce, AskReply::AllowOnce]);
    shows(&bench, HERE, "[1] Buy", None);
    let said = bench.work(&[("show_page", json!({ "address": HERE, "look": true }))]);
    assert!(said[0].0.contains("[1] Buy"), "{}", said[0].0);
    let kinds: Vec<_> = bench.person.tools().into_iter().map(|t| t.0).collect();
    assert_eq!(kinds.last(), Some(&ToolKind::See));
}

#[test]
fn nothing_of_the_page_is_kept_when_the_answer_is_no() {
    let bench = Bench::new("see-page-no", &[AskReply::Deny { why: None }]);
    let photo = bench.folder.path().join("page.png");
    shows(
        &bench,
        "https://bank.example.com/",
        "Balance: 10",
        Some(&photo),
    );
    shows(&bench, "about:blank", "", None);
    let said = bench.work(&[look_closely(), look(), look()]);
    assert!(
        said.iter()
            .all(|(text, failed)| *failed && !text.contains("Balance"))
    );
    assert!(said[0].0.contains("didn't allow"));
    assert!(said[1].0.contains("not the whole address"));
    assert_eq!(said[2].0, "No page is open in the panel.");
    assert!(!photo.exists() && bench.asked().len() == 1);
}
