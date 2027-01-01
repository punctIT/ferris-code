use common::{Activity, ServerEvent, SessionId, SessionKind};

use crate::desk::{Action, Desk};
use crate::panels::listing::Listing;
use crate::panels::{details, sessions};
use crate::samples::{A_CHAT, A_FOLDER, MAIN, Trial, summary};
use crate::text::Row;

const WIDTH: usize = 28;

fn text(rows: &[Row]) -> String {
    rows.iter().map(|row| row.text() + "\n").collect()
}

fn listing(desk: &Desk, height: usize) -> Listing {
    let mut listing = Listing::default();
    listing.fill(sessions::rows(desk, WIDTH), WIDTH);
    listing.resize(height);
    listing
}

#[test]
fn code_and_chats_stand_apart_each_under_its_group() {
    let trial = Trial::in_session("grouped");
    let shown = || text(&sessions::rows(&trial.desk.read(), WIDTH));
    let stands = |shown: &str, names: &[&str]| {
        let places: Vec<_> = names.iter().map(|name| shown.find(name)).collect();
        assert!(places.iter().all(Option::is_some), "{places:?}: {shown}");
        assert!(places.is_sorted(), "{places:?}: {shown}");
    };
    let code = shown();
    stands(
        &code,
        &["New session", "little-shop", "Fix the total", "garden"],
    );
    assert!(
        !code.contains("tides") && !code.contains("summer"),
        "{code}"
    );
    trial.desk.write().act(Action::SwapKind);
    let chats = shown();
    let names = ["New chat", "pinned", "summer", "recents", "tides"];
    stands(&chats, &names);
    assert!(!chats.contains("Fix the total"), "{chats}");
}

#[test]
fn a_tab_says_when_the_other_side_waits() {
    let trial = Trial::in_session("tabs");
    let tabs = || sessions::rows(&trial.desk.read(), WIDTH)[1].text();
    let is = |activity| {
        let session = SessionId(A_CHAT);
        trial.hears(ServerEvent::ActivityChanged { session, activity });
    };
    assert_eq!(tabs().trim_end(), " Chat    Code");
    is(Activity::Thinking);
    assert!(tabs().contains("Chat ●"), "{}", tabs());
    is(Activity::NeedsInput);
    assert!(tabs().contains("Chat ?"), "{}", tabs());
    let mut listing = listing(&trial.desk.read(), 30);
    let pressed = listing.press(2, 1);
    assert_eq!(pressed, Some(Action::SetKind(SessionKind::Chat)));
}

#[test]
fn an_empty_list_says_so() {
    let trial = Trial::connected("empty-list");
    for id in [13, A_CHAT] {
        trial.hears(ServerEvent::SessionDeleted(SessionId(id)));
    }
    trial.desk.write().act(Action::SwapKind);
    let shown = text(&sessions::rows(&trial.desk.read(), WIDTH));
    assert!(shown.contains("No chats yet"), "{shown}");
}

#[test]
fn a_folded_folder_shows_how_many_it_holds() {
    let trial = Trial::in_session("folded");
    let mut desk = trial.desk.write();
    desk.act(Action::Fold("little-shop/".into()));
    let shown = text(&sessions::rows(&desk, WIDTH));
    assert!(!shown.contains("Fix the total"), "{shown}");
    assert!(shown.contains("little-shop  2"), "{shown}");
}

#[test]
fn no_row_is_wider_than_its_panel() {
    let trial = Trial::in_session("narrow");
    trial.has_everything();
    trial.hears(ServerEvent::SessionCreated(summary(
        50,
        "O sesiune cu un nume foarte lung și cu 🦀 și 漢字 în el",
        Some(A_FOLDER),
    )));
    let desk = trial.desk.read();
    for width in [20, 26, 34, 60] {
        let rows = sessions::rows(&desk, width);
        let rows = rows
            .iter()
            .chain(&details::rows(&desk, width))
            .cloned()
            .collect::<Vec<_>>();
        for row in rows {
            assert!(row.width() <= width, "{width}: {:?}", row.text());
        }
    }
}

#[test]
fn the_plus_of_a_folder_starts_a_session_there() {
    let trial = Trial::in_session("plus");
    let mut listing = listing(&trial.desk.read(), 30);
    let rows = sessions::rows(&trial.desk.read(), WIDTH);
    let y = rows
        .iter()
        .position(|row| row.text().contains("little-shop"))
        .unwrap() as i32;
    let pressed = listing.press(WIDTH as i32 - 2, y);
    assert_eq!(pressed, Some(Action::NewIn(A_FOLDER.into())));
    let pressed = listing.press(4, y);
    assert_eq!(pressed, Some(Action::Fold("little-shop/".into())));
}

#[test]
fn arrows_walk_through_everything_and_keep_it_in_sight() {
    let trial = Trial::in_session("arrows");
    let mut listing = listing(&trial.desk.read(), 5);
    let mut met = Vec::new();
    for _ in 0..60 {
        met.extend(listing.chosen());
        listing.step(true);
    }
    for id in [MAIN, 12, 14] {
        let open = Action::Open(SessionId(id));
        assert!(met.contains(&open), "{open:?}");
    }
}

#[test]
fn a_long_list_shows_only_the_newest_until_asked() {
    let trial = Trial::connected("long-list");
    for id in 60..80 {
        let name = format!("Session {id}");
        trial.hears(ServerEvent::SessionCreated(summary(
            id,
            &name,
            Some(A_FOLDER),
        )));
    }
    let count = || {
        let shown = text(&sessions::rows(&trial.desk.read(), WIDTH));
        (shown.matches("Session ").count(), shown.contains("All "))
    };
    let (few, has_more) = count();
    assert!(few < 10 && has_more, "{few}");
    trial
        .desk
        .write()
        .act(Action::ShowAll("little-shop/".into()));
    assert_eq!(count(), (20, false));
}

#[test]
fn every_part_is_there_and_an_empty_one_says_none() {
    let trial = Trial::in_session("none");
    let mcp = || {
        let shown = text(&details::rows(&trial.desk.read(), WIDTH));
        for name in ["Context", "Tasks", "Agents", "Changes", "Processes"] {
            assert!(shown.contains(name), "{name}: {shown}");
        }
        let row = shown.lines().find(|row| row.contains("MCP"));
        row.expect("the servers").to_owned()
    };
    assert!(mcp().ends_with("none"));
    trial.has_everything();
    assert!(!mcp().contains("none"));
}

#[test]
fn a_folded_part_keeps_its_name_and_count() {
    let trial = Trial::in_session("folded-part");
    trial.desk.write().act(Action::Fold("Tasks".into()));
    let shown = text(&details::rows(&trial.desk.read(), WIDTH));
    assert!(
        shown.contains("Tasks ▸") && shown.contains("2 of 4"),
        "{shown}"
    );
    assert!(!shown.contains("Write a test"), "{shown}");
}
