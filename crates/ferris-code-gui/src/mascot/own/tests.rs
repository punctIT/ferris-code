use eframe::egui::{Pos2, Rect, vec2};

use super::stage::{act, place};
use super::*;
use crate::mascot::Cue;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

#[test]
fn a_state_without_films_borrows_the_nearest_one() {
    let mut cat = OwnMascot::new("Miso", true);
    cat.plays(MascotState::Idle, paths(&["sit.gif"]));
    cat.plays(MascotState::Sleeping, paths(&["nap.gif"]));
    cat.plays(MascotState::Thinking, paths(&["hm.gif"]));
    for state in MascotState::ALL {
        let film = match state {
            MascotState::Sleeping | MascotState::Offline => "nap.gif",
            MascotState::Thinking | MascotState::Working => "hm.gif",
            _ => "sit.gif",
        };
        assert_eq!(cat.films(state), paths(&[film]), "{state:?}");
    }
}

#[test]
fn several_films_take_turns() {
    let idle = Cue::from(MascotState::Idle);
    let acts = [0.0, 13.0, 25.0, 37.0].map(|passed| act(idle, passed, 3, false));
    assert_eq!(acts, [0, 1, 2, 0]);
    assert_eq!(act(idle, 25.0, 3, true), 0);
    assert_eq!(act(idle, 25.0, 0, false), 0);
}

#[test]
fn it_stands_on_the_ground_and_fits_its_room() {
    let ground = Rect::from_min_size(Pos2::new(100.0, 100.0), vec2(120.0, 60.0));
    for size in [vec2(64.0, 64.0), vec2(300.0, 40.0), vec2(10.0, 90.0)] {
        let at = place(ground, size);
        assert!((at.bottom() - ground.bottom()).abs() < 0.01);
        assert!((at.center().x - ground.center().x).abs() < 0.01);
        assert!((at.aspect_ratio() - size.x / size.y).abs() < 0.01);
        assert!(at.height() <= 90.01 && at.width() <= 156.01);
    }
}
