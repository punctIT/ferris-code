use eframe::egui::Color32;

use super::*;
use crate::state::side_panels::studio::design::Rule;
use crate::state::side_panels::studio::stage::Picked;

const PAGE: &str = "<main><h1>Hello</h1>\n<p class=\"a\">One</p>\n<p>Two</p></main>";
const HOME: &str = "designs/home.html";
const CART: &str = "designs/cart.html";

fn design() -> Design {
    let mut design = Design::default();
    design.follow(1, PAGE);
    design.orders();
    design
}

fn picked(design: &Design, part: usize) -> Picked {
    let words = design.markup.words(&design.text, part);
    Picked {
        part,
        text: words.map(|words| design.text[words].to_owned()),
        ..Picked::default()
    }
}

fn pick(design: &mut Design, part: usize) {
    design.picked(picked(design, part));
}

fn info(path: &str, place: Option<At>) -> DesignInfo {
    DesignInfo {
        path: path.into(),
        version: 1,
        place,
    }
}

fn board() -> Board {
    let mut board = Board::default();
    board.list(&[info(HOME, None), info(CART, Some([5, 6]))]);
    board.follow(|path| Some((1, if path == HOME { PAGE } else { "<p>Cart</p>" })));
    board
}

fn say(board: &mut Board, page: Option<&str>, said: Said) {
    board.hear(Heard {
        page: page.map(str::to_owned),
        said,
    });
}

fn told(board: &mut Board) -> Vec<(Option<String>, Order)> {
    let told = board.orders().into_iter();
    told.map(|told| (told.page, told.order)).collect()
}

#[test]
fn the_text_and_the_look_change_in_the_file() {
    let mut design = design();
    pick(&mut design, 1);
    assert_eq!(design.words(), Some("Hello"));
    design.reword(0.0, "");
    design.reword(0.1, "A < B & C");
    design.restyle(0.2, Rule::Color(Color32::from_rgb(1, 2, 255)));
    design.restyle(0.3, Rule::Size(31.6));
    let title = "<h1 style=\"color: #0102ff; font-size: 32px\">A &lt; B &amp; C</h1>";
    assert!(design.text.starts_with(&format!("<main>{title}\n<p")));
    let orders = design.orders();
    assert_eq!(orders.len(), 4);
    assert_eq!(orders[1], Order::Reword("A < B & C".into()));
    design.reword(5.0, "Bye");
    assert!(design.text.contains("font-size: 32px\">Bye</h1>"));
}

#[test]
fn parts_move_multiply_and_go_away() {
    let mut design = design();
    pick(&mut design, 3);
    design.shift(0.0, true);
    let moved = "<main><h1>Hello</h1>\n<p>Two</p>\n<p class=\"a\">One</p></main>";
    assert_eq!(design.text, moved);
    assert_eq!(design.chosen.as_ref().unwrap().look.part, 2);
    design.shift(0.1, false);
    assert_eq!(design.text, PAGE);
    assert_eq!(design.chosen.as_ref().unwrap().look.part, 3);
    design.shift(0.2, false);
    assert_eq!(design.text, PAGE);
    design.copy(0.3);
    assert!(design.text.ends_with("<p>Two</p><p>Two</p></main>"));
    assert_eq!(design.chosen.as_ref().unwrap().look.part, 4);
    design.remove(0.4);
    assert_eq!(design.text, PAGE);
    assert!(design.chosen.is_none());
}

#[test]
fn steps_can_be_taken_back() {
    let mut design = design();
    pick(&mut design, 1);
    for (now, words) in [(0.0, "H"), (0.2, "Hi"), (3.0, "Hi!")] {
        design.reword(now, words);
    }
    design.undo(4.0);
    assert!(design.text.contains("<h1>Hi</h1>"));
    design.undo(4.1);
    assert_eq!(design.text, PAGE);
    assert!(!design.can_undo());
}

#[test]
fn a_page_changed_by_the_agent_is_shown_anew() {
    let mut design = design();
    pick(&mut design, 1);
    design.reword(0.0, "Mine");
    assert_eq!(design.save_in(0.1), Some(0.300_000_000_000_000_04));
    let (mine, version) = design.save(0.5);
    assert_eq!(version, 1);
    assert!(!design.is_saved());
    design.orders();
    design.reword(3.0, "Mine too");
    assert_eq!(design.save_in(3.5), Some(2.0));
    assert_eq!(design.save(5.5), (mine.clone(), 1));
    assert!(!design.follow(2, &mine));
    assert!(design.text.contains("Mine too") && !design.is_saved());
    let (mine, version) = design.save(5.6);
    assert_eq!((mine.contains("Mine too"), version), (true, 2));
    assert!(!design.follow(3, &mine));
    assert!(design.is_saved() && design.can_undo());
    assert!(matches!(&design.orders()[..], [Order::Reword(_)]));
    assert!(design.follow(4, "<p>From the agent</p>"));
    assert!(design.chosen.is_none() && !design.can_undo());
    assert!(matches!(&design.orders()[..], [Order::Show { .. }]));
}

#[test]
fn the_agent_is_told_which_part_is_meant() {
    let mut design = design();
    pick(&mut design, 1);
    let told = design.about_the_chosen(HOME);
    let expected = "In `designs/home.html`, change the <h1> \"Hello\": ";
    assert_eq!(told.as_deref(), Some(expected));
}

#[test]
fn every_page_is_on_the_board_in_its_place() {
    let mut board = board();
    say(&mut board, None, Said::Ready);
    let orders = told(&mut board);
    let Order::Pages(spots) = &orders[0].1 else {
        panic!("{orders:?}");
    };
    let spots: Vec<_> = spots.iter().map(|spot| (&*spot.name, spot.at)).collect();
    assert_eq!(spots, [("home", None), ("cart", Some([5, 6]))]);
    assert_eq!(orders[1], (None, Order::Hold(Tool::Look)));
    let Order::Show { html, width, .. } = &orders[2].1 else {
        panic!("{orders:?}");
    };
    assert_eq!((orders[2].0.as_deref(), *width), (Some(HOME), 1280));
    assert!(html.contains("<h1 data-ferris=\"1\">") && !html.contains("<script>"));
    assert!(matches!(orders[3].1, Order::Show { .. }));
    assert_eq!(orders[4], (None, Order::Focus));
    assert!(told(&mut board).is_empty());

    say(&mut board, Some(HOME), Said::Moved([-3, 9]));
    assert!(!board.is_saved());
    assert_eq!(board.moves(), [(HOME.to_owned(), [-3, 9])]);
    board.list(&[info(HOME, Some([-3, 9]))]);
    assert_eq!(told(&mut board).len(), 1);
    assert_eq!(board.designs().count(), 1);
}

#[test]
fn a_page_that_is_opened_before_it_is_known_comes_into_view() {
    let mut board = Board::default();
    board.open(CART);
    assert!(board.focused().is_none() && !board.is_empty());
    board.list(&[info(HOME, None), info(CART, None)]);
    assert_eq!(board.focused().unwrap().0, CART);
    let last = told(&mut board).pop();
    assert_eq!(last, Some((Some(CART.into()), Order::GoTo)));
    board.list(&[info(HOME, None)]);
    assert!(board.focused().is_none());
    board.add_guest("src/index.html");
    board.list(&[]);
    assert_eq!(board.guests().collect::<Vec<_>>(), ["src/index.html"]);
}

#[test]
fn a_page_in_use_runs_its_scripts_and_leads_to_the_others() {
    let mut board = board();
    say(&mut board, None, Said::Ready);
    board.hold(Tool::Try);
    assert_eq!(board.focused().unwrap().0, HOME);
    let tried = |board: &mut Board| {
        let mut orders = told(board).into_iter();
        orders.find_map(|(page, order)| match order {
            Order::Try(html) => Some((page.unwrap(), html)),
            _ => None,
        })
    };
    let (page, html) = tried(&mut board).unwrap();
    assert_eq!(page, HOME);
    assert!(html.contains("<script>") && !html.contains("data-ferris"));
    assert_eq!(tried(&mut board), None);
    say(&mut board, Some(HOME), Said::Went("CART.html".into()));
    assert_eq!(tried(&mut board).unwrap().0, CART);
    say(&mut board, Some(CART), Said::Went("nowhere.html".into()));
    assert_eq!(tried(&mut board), None);
    board.follow(|path| (path == CART).then_some((2, "<p>New</p>")));
    assert!(tried(&mut board).unwrap().1.contains("New"));
    say(&mut board, None, Said::Stopped);
    assert_eq!(board.tool(), Tool::Look);
}

#[test]
fn one_part_of_one_page_is_chosen() {
    let mut board = board();
    board.hold(Tool::Change);
    let look = picked(board.designs().next().unwrap().1, 1);
    say(&mut board, Some(HOME), Said::Picked(look.clone()));
    assert_eq!(board.focused().unwrap().0, HOME);
    let chosen = |board: &mut Board| -> Vec<bool> {
        let designs = board.designs();
        designs.map(|(_, design)| design.chosen.is_some()).collect()
    };
    assert_eq!(chosen(&mut board), [true, false]);
    say(
        &mut board,
        Some(CART),
        Said::Picked(Picked { part: 0, ..look }),
    );
    assert_eq!(chosen(&mut board), [false, true]);
    say(&mut board, Some(CART), Said::Left);
    assert_eq!(chosen(&mut board), [false, false]);
}

#[test]
fn a_page_can_be_seen_on_another_screen() {
    let mut design = Design::default();
    design.follow(1, "<meta name=viewport content='width=390'><p>a");
    assert_eq!(design.width(), 390);
    design.fit(Screen::Tablet);
    assert_eq!(design.width(), 820);
    design.fit(Screen::Phone);
    assert_eq!(design.width(), 390);
}
