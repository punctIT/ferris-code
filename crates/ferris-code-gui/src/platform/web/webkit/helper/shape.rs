use std::ops::Range;

use crate::platform::web::{Area, Place};

fn cut(row: i32, area: Area, rounding: i32) -> i32 {
    let into = (row - area.top).min(area.bottom - 1 - row);
    if into >= rounding {
        return 0;
    }
    let radius = f64::from(rounding);
    let up = radius - f64::from(into) - 0.5;
    (radius - (radius * radius - up * up).max(0.0).sqrt()).round() as i32
}

fn across(row: i32, area: Area, rounding: i32) -> Option<Range<i32>> {
    if !(area.top..area.bottom).contains(&row) {
        return None;
    }
    let cut = cut(row, area, rounding);
    let across = area.left + cut..area.right - cut;
    (!across.is_empty()).then_some(across)
}

fn without(parts: Vec<Range<i32>>, hole: &Range<i32>) -> Vec<Range<i32>> {
    let cut = |part: Range<i32>| {
        [
            part.start..part.end.min(hole.start),
            part.start.max(hole.end)..part.end,
        ]
    };
    let left = parts.into_iter().flat_map(cut);
    left.filter(|part| !part.is_empty()).collect()
}

pub fn seen(place: &Place) -> Vec<Area> {
    let page = place.area.inside(place.area);
    let covered: Vec<_> = place
        .covered
        .iter()
        .map(|covered| covered.past_the_edge(place.area, place.rounding))
        .map(|covered| covered.inside(place.area))
        .collect();
    let mut areas: Vec<Area> = Vec::new();
    let mut before = Vec::new();
    for row in 0..page.bottom {
        let mut parts: Vec<_> = across(row, page, place.rounding).into_iter().collect();
        for covered in &covered {
            if let Some(hole) = across(row, *covered, place.rounding) {
                parts = without(parts, &hole);
            }
        }
        if parts == before {
            let last = areas.len() - parts.len();
            areas[last..].iter_mut().for_each(|area| area.bottom += 1);
        } else {
            areas.extend(parts.iter().map(|part| Area {
                left: part.start,
                top: row,
                right: part.end,
                bottom: row + 1,
            }));
            before = parts;
        }
    }
    areas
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

    fn place(covered: Vec<Area>, rounding: i32) -> Place {
        Place {
            area: area(100, 50, 500, 350),
            covered,
            rounding,
        }
    }

    #[test]
    fn a_page_alone_is_whole() {
        assert_eq!(seen(&place(Vec::new(), 0)), [area(0, 0, 400, 300)]);
    }

    #[test]
    fn a_menu_leaves_a_hole() {
        let menu = area(200, 100, 300, 150);
        let expected = [
            area(0, 0, 400, 50),
            area(0, 50, 100, 100),
            area(200, 50, 400, 100),
            area(0, 100, 400, 300),
        ];
        assert_eq!(seen(&place(vec![menu], 0)), expected);
    }

    #[test]
    fn corners_are_round_and_alike() {
        let seen = seen(&place(Vec::new(), 12));
        let (first, last) = (seen[0], seen[seen.len() - 1]);
        assert!(first.left > 4 && first.right == 400 - first.left);
        assert_eq!((first.left, first.right), (last.left, last.right));
        assert_eq!((first.top, last.bottom), (0, 300));
        assert!(seen.contains(&area(0, 12, 400, 288)) || seen.iter().any(|part| part.left == 0));
        let height: i32 = seen.iter().map(|part| part.bottom - part.top).sum();
        assert_eq!(height, 300);
    }

    #[test]
    fn a_page_under_a_whole_cover_is_not_seen() {
        assert!(seen(&place(vec![area(0, 0, 900, 900)], 0)).is_empty());
    }
}
