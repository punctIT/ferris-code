use eframe::egui::{Pos2, Rect, pos2};

const CLEAR: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub toward: Pos2,
    pub left: f32,
}

pub fn route(from: Pos2, to: Pos2, walls: &[Rect], bounds: Rect) -> Leg {
    let blocked = |p: Pos2| walls.iter().any(|w| inside(*w, p));
    if !blocked(from) {
        return around(from, to, walls, bounds);
    }
    walls
        .iter()
        .filter(|w| inside(**w, from))
        .flat_map(|w| exits(*w, from))
        .filter(|exit| bounds.contains(*exit) && !blocked(*exit))
        .map(|exit| Leg {
            toward: exit,
            left: from.distance(exit) + around(exit, to, walls, bounds).left,
        })
        .min_by(|a, b| a.left.total_cmp(&b.left))
        .unwrap_or(straight(from, to))
}

fn straight(from: Pos2, to: Pos2) -> Leg {
    Leg {
        toward: to,
        left: from.distance(to),
    }
}

fn exits(wall: Rect, p: Pos2) -> [Pos2; 4] {
    let out = wall.expand(CLEAR);
    [
        pos2(p.x, out.top()),
        pos2(p.x, out.bottom()),
        pos2(out.left(), p.y),
        pos2(out.right(), p.y),
    ]
}

fn around(from: Pos2, to: Pos2, walls: &[Rect], bounds: Rect) -> Leg {
    let mut stops = vec![to];
    for wall in walls {
        let w = wall.expand(CLEAR);
        stops.extend(
            [
                w.left_top(),
                w.right_top(),
                w.left_bottom(),
                w.right_bottom(),
            ]
            .into_iter()
            .filter(|p| bounds.contains(*p) && !walls.iter().any(|w| inside(*w, *p))),
        );
    }
    let mut left = vec![f32::INFINITY; stops.len()];
    left[0] = 0.0;
    let mut open: Vec<usize> = (0..stops.len()).collect();
    while let Some(at) = open
        .iter()
        .enumerate()
        .min_by(|a, b| left[*a.1].total_cmp(&left[*b.1]))
        .map(|(i, _)| i)
    {
        let near = open.swap_remove(at);
        for &far in &open {
            if clear(stops[near], stops[far], walls) {
                left[far] = left[far].min(left[near] + stops[near].distance(stops[far]));
            }
        }
    }
    stops
        .iter()
        .zip(&left)
        .filter(|(stop, _)| from.distance(**stop) > 0.01 && clear(from, **stop, walls))
        .map(|(stop, rest)| Leg {
            toward: *stop,
            left: from.distance(*stop) + rest,
        })
        .filter(|leg| leg.left.is_finite())
        .min_by(|a, b| a.left.total_cmp(&b.left))
        .unwrap_or(straight(from, to))
}

fn inside(wall: Rect, p: Pos2) -> bool {
    p.x > wall.left() && p.x < wall.right() && p.y > wall.top() && p.y < wall.bottom()
}

fn clear(a: Pos2, b: Pos2, walls: &[Rect]) -> bool {
    !walls.iter().any(|w| crosses(*w, a, b))
}

fn crosses(wall: Rect, a: Pos2, b: Pos2) -> bool {
    let (mut enter, mut leave) = (0.0f32, 1.0f32);
    for axis in 0..2 {
        let (start, step) = (a[axis], b[axis] - a[axis]);
        let (lo, hi) = (wall.min[axis], wall.max[axis]);
        if step.abs() < 1e-4 {
            if start <= lo || start >= hi {
                return false;
            }
            continue;
        }
        let (t0, t1) = ((lo - start) / step, (hi - start) / step);
        enter = enter.max(t0.min(t1));
        leave = leave.min(t0.max(t1));
    }
    enter < leave
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
    const BOX: Rect = Rect::from_min_max(pos2(300.0, 300.0), pos2(700.0, 500.0));

    fn walk(mut at: Pos2, to: Pos2, walls: &[Rect]) -> Vec<Pos2> {
        let mut path = vec![at];
        for _ in 0..4000 {
            let leg = route(at, to, walls, WINDOW);
            if leg.left < 1.0 {
                return path;
            }
            at += (leg.toward - at).normalized() * leg.left.min(1.0);
            path.push(at);
        }
        panic!("never got to {to:?}, stopped at {at:?}");
    }

    #[test]
    fn open_ground_is_a_straight_line() {
        let leg = route(pos2(100.0, 100.0), pos2(900.0, 100.0), &[BOX], WINDOW);
        assert_eq!(leg.toward, pos2(900.0, 100.0));
        assert_eq!(leg.left, 800.0);
    }

    #[test]
    fn he_walks_around_the_box() {
        let to = pos2(600.0, 200.0);
        for from in [
            pos2(500.0, 600.0),
            pos2(320.0, 700.0),
            pos2(650.0, 520.0),
            pos2(100.0, 450.0),
        ] {
            let path = walk(from, to, &[BOX]);
            assert!(path.iter().all(|p| !inside(BOX, *p)), "{from:?}");
        }
        let right = walk(pos2(600.0, 600.0), to, &[BOX]);
        assert!(right.iter().any(|p| p.x > 699.0));
    }

    #[test]
    fn he_leaves_the_box_by_the_way_that_is_shorter_overall() {
        let to = pos2(600.0, 200.0);
        let leg = route(pos2(500.0, 360.0), to, &[BOX], WINDOW);
        assert_eq!(leg.toward, pos2(500.0, 299.0));
        let path = walk(pos2(500.0, 490.0), to, &[BOX]);
        let left_at = path.iter().position(|p| !inside(BOX, *p)).unwrap();
        assert!(path[left_at..].iter().all(|p| !inside(BOX, *p)));
    }

    #[test]
    fn overlapping_boxes_are_one_obstacle() {
        let title = Rect::from_min_max(pos2(200.0, 180.0), pos2(500.0, 320.0));
        let to = pos2(620.0, 240.0);
        let path = walk(pos2(100.0, 240.0), to, &[title, BOX]);
        assert!(path.iter().all(|p| !inside(title, *p) && !inside(BOX, *p)));
        assert!(path.iter().any(|p| p.y < 180.0));
    }

    #[test]
    fn without_a_way_around_he_goes_straight() {
        let wide = Rect::from_min_max(pos2(-50.0, 300.0), pos2(1050.0, 500.0));
        let to = pos2(500.0, 100.0);
        let leg = route(pos2(500.0, 700.0), to, &[wide], WINDOW);
        assert_eq!(leg.toward, to);
    }
}
