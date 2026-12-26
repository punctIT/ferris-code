use super::*;
use crate::state::side_panels::studio::stage::Side;

#[test]
fn every_page_is_on_the_board_in_its_place() {
    let mut board = board();
    board.wear([("accent", "#ff0000".to_owned())].into());
    say(&mut board, None, Said::Ready);
    let orders = told(&mut board);
    assert!(matches!(&orders[0].1, Order::Colors(colors) if colors.len() == 1));
    assert_eq!(orders[1].1, Order::Arrange(Habits::default()));
    let Order::Pages(spots) = &orders[2].1 else {
        panic!("{orders:?}");
    };
    let spots: Vec<_> = spots.iter().map(|spot| (&*spot.name, spot.at)).collect();
    assert_eq!(spots, [("home", None), ("cart", Some([5, 6]))]);
    assert_eq!(orders[3], (None, Order::Hold(Tool::Change)));
    let Order::Show { html, width, .. } = &orders[4].1 else {
        panic!("{orders:?}");
    };
    assert_eq!((orders[4].0.as_deref(), *width), (Some(HOME), 1280));
    assert!(html.contains("<h1 data-ferris=\"1\">") && !html.contains("<script>"));
    assert!(matches!(orders[5].1, Order::Show { .. }));
    assert_eq!(orders[6], (None, Order::Focus));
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
    say(&mut board, None, Said::Tried);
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
    assert_eq!(board.tool, Tool::Change);
}

#[test]
fn one_part_of_one_page_is_chosen_and_changed() {
    let mut board = board();
    told(&mut board);
    let chosen = |board: &mut Board| -> Vec<Option<usize>> {
        board.designs().map(|(_, design)| design.chosen).collect()
    };
    say(&mut board, Some(HOME), Said::Picked(1));
    assert_eq!(board.focused().unwrap().0, HOME);
    assert_eq!(chosen(&mut board), [Some(1), None]);
    say(&mut board, Some(CART), Said::Picked(0));
    assert_eq!(chosen(&mut board), [None, Some(0)]);
    say(&mut board, Some(CART), Said::Changed(written(0, "Basket")));
    assert_eq!(board.focused().unwrap().1.text, "<p>Basket</p>");
    say(&mut board, Some(CART), Said::Asked(0));
    let asked = "In `designs/cart.html`, change the <p> \"Basket\": ";
    assert_eq!(board.question.as_deref(), Some(asked));
    say(&mut board, Some(CART), Said::Undone);
    assert_eq!(board.focused().unwrap().1.text, "<p>Cart</p>");
    say(&mut board, Some(CART), Said::Left);
    assert_eq!(chosen(&mut board), [None, None]);
}

#[test]
fn a_change_to_a_page_that_is_no_longer_shown_is_not_made() {
    let mut board = board();
    told(&mut board);
    say(&mut board, Some(HOME), Said::Changed(removed(1)));
    let after = board.focused().unwrap().1.text.clone();
    assert!(!after.contains("Hello"));
    say(&mut board, Some(HOME), Said::Changed(removed(1)));
    assert_eq!(board.focused().unwrap().1.text, after);
    told(&mut board);
    say_in(&mut board, Some(HOME), Some(1), Said::Changed(removed(1)));
    assert_eq!(board.focused().unwrap().1.text, after);
    say_in(&mut board, Some(HOME), Some(2), Said::Changed(removed(1)));
    assert!(!board.focused().unwrap().1.text.contains("One"));
}

#[test]
fn a_page_shown_on_another_screen_is_looked_at() {
    let mut board = board();
    told(&mut board);
    say(&mut board, Some(CART), Said::Fitted(Screen::Phone));
    let orders = told(&mut board);
    assert!(matches!(orders[0].1, Order::Show { width: 390, .. }));
    assert_eq!(orders[1], (Some(CART.into()), Order::GoTo));
}

#[test]
fn the_tools_stay_where_the_user_put_them() {
    let mut board = board();
    told(&mut board);
    let habits = Habits {
        adjusts: true,
        side: Side::Left,
        hidden: false,
    };
    say(&mut board, None, Said::Arranged(habits));
    board.arrange(habits);
    assert!(told(&mut board).is_empty());
    board.arrange(Habits::default());
    assert_eq!(told(&mut board)[0].1, Order::Arrange(Habits::default()));
}
