use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub area: Area,
    pub covered: Vec<Area>,
    pub rounding: i32,
}

impl Area {
    pub fn inside(self, page: Self) -> Self {
        Self {
            left: self.left - page.left,
            top: self.top - page.top,
            right: self.right - page.left,
            bottom: self.bottom - page.top,
        }
    }

    pub fn past_the_edge(self, page: Self, by: i32) -> Self {
        let out = |touches: bool| if touches { by } else { 0 };
        Self {
            left: self.left - out(self.left <= page.left),
            top: self.top - out(self.top <= page.top),
            right: self.right + out(self.right >= page.right),
            bottom: self.bottom + out(self.bottom >= page.bottom),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(left: i32, top: i32, right: i32, bottom: i32) -> Area {
        Area {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn a_menu_that_starts_above_the_page_has_no_corners_at_its_edge() {
        let page = area(100, 50, 500, 900);
        let menu = area(200, 50, 400, 90);
        assert_eq!(menu.past_the_edge(page, 8), area(200, 42, 400, 90));
        let below = area(200, 60, 400, 90);
        assert_eq!(below.past_the_edge(page, 8), below);
        assert_eq!(page.past_the_edge(page, 8), area(92, 42, 508, 908));
        assert_eq!(menu.inside(page), area(100, 0, 300, 40));
    }
}
