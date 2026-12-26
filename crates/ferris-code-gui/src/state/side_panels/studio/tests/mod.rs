mod board;
mod changes;
mod words;

use super::*;
use crate::state::side_panels::studio::stage::{Edit, Heard, Look, Said, Screen};

const PAGE: &str = "<main><h1>Hello</h1>\n<p class=\"a\">One</p>\n<p>Two</p></main>";
const HOME: &str = "designs/home.html";
const CART: &str = "designs/cart.html";

fn design() -> Design {
    let mut design = Design::default();
    design.follow(1, PAGE);
    design.show();
    design
}

fn look(part: usize, rules: &[(&str, &str)]) -> Look {
    let rules = rules
        .iter()
        .map(|(name, value)| ((*name).into(), (*value).into()));
    let rules = rules.collect();
    Look { part, rules }
}

fn styled(part: usize, rules: &[(&str, &str)]) -> Edit {
    Edit::Styled(vec![look(part, rules)])
}

fn removed(part: usize) -> Edit {
    let looks = Vec::new();
    Edit::Removed { part, looks }
}

fn written(part: usize, html: &str) -> Edit {
    Edit::Written {
        part,
        html: html.to_owned(),
        looks: Vec::new(),
    }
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

fn say_in(board: &mut Board, page: Option<&str>, edition: Option<u64>, said: Said) {
    let page = page.map(str::to_owned);
    board.hear(
        0.0,
        Heard {
            page,
            edition,
            said,
        },
    );
}

fn say(board: &mut Board, page: Option<&str>, said: Said) {
    say_in(board, page, page.map(|_| 1), said);
}

fn told(board: &mut Board) -> Vec<(Option<String>, Order)> {
    let told = board.orders().into_iter();
    told.map(|told| (told.page, told.order)).collect()
}
