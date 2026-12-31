use appcui::graphics::{Size, Surface};
use appcui::input::KeyCode;
use common::{Activity, ServerEvent, SessionId};

use crate::desk::Desk;
use crate::samples::{MAIN, Trial, press};
use crate::stage::parts::Parts;

const WIDTH: u32 = 84;

fn at_work(name: &str) -> Trial {
    let trial = Trial::in_session(name);
    let session = SessionId(MAIN);
    let activity = Activity::Thinking;
    trial.hears(ServerEvent::ActivityChanged { session, activity });
    trial.desk.write().shows_details = false;
    trial
}

fn rows(trial: &Trial, height: u32) -> Vec<String> {
    let desk = trial.desk.read();
    let mut parts = Parts::default();
    let size = Size::new(WIDTH, height);
    parts.lay_out(&desk, size);
    painted(&parts, &desk, size)
}

fn painted(parts: &Parts, desk: &Desk, size: Size) -> Vec<String> {
    let mut surface = Surface::new(size.width, size.height);
    parts.paint(&mut surface, desk, true);
    let sign = |x, y| surface.char(x, y).map(|cell| cell.code);
    let row = |y| (0..size.width as i32).filter_map(|x| sign(x, y)).collect();
    (0..size.height as i32).map(row).collect()
}

#[test]
fn a_tiny_ferris_stands_beside_what_the_agent_does() {
    for height in [18, 22, 40] {
        let trial = at_work("tiny-ferris");
        let rows = rows(&trial, height);
        let said = rows.iter().find(|row| row.contains("Thinking…"));
        let said = said.expect("what the agent does");
        let before = said.split("Thinking…").next().unwrap_or_default();
        assert!(
            before.contains('▄') && before.trim_start().chars().count() < 14,
            "{said}"
        );
        assert!(
            said.contains("esc to stop") && !said.contains('●'),
            "{said}"
        );
    }
}

#[test]
fn he_stays_in_sight_while_somebody_reads_above() {
    let trial = at_work("reads-above");
    let desk = trial.desk.read();
    let mut parts = Parts::default();
    let size = Size::new(WIDTH, 24);
    parts.lay_out(&desk, size);
    parts.key(press(KeyCode::PageUp), &desk);
    parts.lay_out(&desk, size);
    let rows = painted(&parts, &desk, size);
    let said = rows.iter().rev().find(|row| row.contains("Thinking…"));
    assert!(said.is_some_and(|row| row.contains('▄')), "{rows:#?}");
}
