use std::collections::BTreeSet;

use appcui::graphics::Surface;

use super::*;
use crate::samples::Trial;

const MOODS: [Mood; 10] = [
    Mood::Idle,
    Mood::Thinks,
    Mood::Works,
    Mood::Asks,
    Mood::Rests,
    Mood::Sleeps,
    Mood::Offline,
    Mood::Happy,
    Mood::Hurt,
    Mood::Poked,
];
const COLUMNS: u32 = 38;
const ROWS: u32 = 11;
const A_FRAME: f64 = 0.125;

fn seen(surface: &Surface) -> String {
    let size = surface.size();
    let (wide, tall) = (size.width as i32, size.height as i32);
    let cells = (0..wide * tall).filter_map(|i| {
        let cell = surface.char(i % wide, i / wide)?;
        Some(format!(
            "{:?}{:?}{}",
            cell.foreground, cell.background, cell.code
        ))
    });
    cells.collect()
}

fn shown(mood: Mood, since: Option<f64>) -> String {
    let mut canvas = Canvas::new(COLUMNS, ROWS);
    play(&mut canvas, (19.0, 20.0), 0.0, mood, since);
    let mut surface = Surface::new(COLUMNS, ROWS);
    canvas.paint(&mut surface, 0, 0);
    seen(&surface)
}

#[test]
fn he_does_several_things_in_every_mood_and_moves_all_the_time() {
    for mood in MOODS {
        let acts = acts::of(mood).len();
        assert!(
            acts >= 3 || matches!(mood, Mood::Sleeps | Mood::Poked),
            "{mood:?}"
        );
        for act in 0..acts {
            let start = act as f64 * AN_ACT;
            let frames = (0..(AN_ACT / A_FRAME) as u32)
                .map(|frame| shown(mood, Some(start + f64::from(frame) * A_FRAME)));
            let frames: BTreeSet<String> = frames.collect();
            assert!(frames.len() > 6, "{mood:?} {act}: {}", frames.len());
        }
    }
}

#[test]
fn he_sits_still_when_asked() {
    assert_eq!(shown(Mood::Works, None), shown(Mood::Works, Some(A_STILL)));
}

#[test]
fn the_tiny_one_moves_until_he_sleeps() {
    let trial = Trial::in_session("tiny");
    trial.desk.write().saved.is_still = false;
    let frames = || -> BTreeSet<String> {
        let frame = |_| {
            trial.desk.write().skips(0.25);
            let mut surface = Surface::new(40, 3);
            tiny::paint(&mut surface, &trial.desk.read(), (2, 1), 28);
            seen(&surface)
        };
        (0..64).map(frame).collect()
    };
    assert!(frames().len() > 12);
    trial.desk.write().skips(FALLS_ASLEEP);
    let _ = frames();
    assert_eq!(frames().len(), 1);
}
