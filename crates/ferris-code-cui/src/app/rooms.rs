use crate::desk::{Desk, Panel};

pub const WIDEST: i32 = 64;

const ROOM_FOR_TALK: i32 = 72;
const ROOM_BESIDE_ONE: i32 = 58;
const THE_EDGE: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rooms {
    pub left: i32,
    pub right: i32,
    pub whole: i32,
}

impl Rooms {
    pub fn of(desk: &Desk, whole: i32) -> Self {
        let saved = &desk.saved;
        let width = |panel, width: u16| i32::from(width).clamp(narrowest(panel), WIDEST);
        let left = width(Panel::Sessions, saved.sessions_width);
        let right = width(Panel::Details, saved.details_width);
        let in_session = desk.shown.is_some() && !desk.is_chat();
        let shows = |panel| match panel {
            Panel::Sessions => saved.shows_sessions,
            Panel::Details => saved.shows_details && in_session,
        };
        let has_room = |panels: i32, talk: i32| whole - panels - THE_EDGE >= talk;
        let both = has_room(left + right + THE_EDGE, ROOM_FOR_TALK);
        let first = desk.asked.filter(|_| in_session);
        let first = first.unwrap_or(if in_session {
            Panel::Details
        } else {
            Panel::Sessions
        });
        let take = |panel, width| {
            let fits = both && in_session || panel == first && has_room(width, ROOM_BESIDE_ONE);
            if shows(panel) && fits { width } else { 0 }
        };
        Self {
            left: take(Panel::Sessions, left),
            right: take(Panel::Details, right),
            whole,
        }
    }

    pub fn middle(self) -> (i32, i32) {
        let start = edge_after(self.left);
        (start, self.whole - start - edge_after(self.right))
    }
}

pub fn narrowest(panel: Panel) -> i32 {
    match panel {
        Panel::Sessions => 24,
        Panel::Details => 32,
    }
}

fn edge_after(width: i32) -> i32 {
    if width > 0 { width + THE_EDGE } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::Trial;

    #[test]
    fn a_panel_has_all_its_room_or_is_not_there() {
        let trial = Trial::in_session("rooms");
        let desk = trial.desk.read();
        for whole in 20..260 {
            let rooms = Rooms::of(&desk, whole);
            let (start, width) = rooms.middle();
            assert_eq!(start + width + edge_after(rooms.right), whole);
            assert!(width >= whole.min(ROOM_BESIDE_ONE), "{whole}: {rooms:?}");
            let wanted = i32::from(desk.saved.details_width);
            assert!([0, wanted].contains(&rooms.right), "{whole}: {rooms:?}");
        }
        assert_eq!(Rooms::of(&desk, 80).right, 0);
        assert!(Rooms::of(&desk, 120).right > 0);
        assert!(Rooms::of(&desk, 160).left > 0);
    }

    #[test]
    fn a_usual_screen_has_one_panel_at_a_time() {
        let trial = Trial::in_session("rooms-one");
        let shown = || {
            let rooms = Rooms::of(&trial.desk.read(), 120);
            let mut desk = trial.desk.write();
            (desk.shows_sessions, desk.shows_details) = (rooms.left > 0, rooms.right > 0);
            (rooms.left > 0, rooms.right > 0)
        };
        assert_eq!(shown(), (false, true));
        trial.desk.write().turn_panel(Panel::Sessions);
        assert_eq!(shown(), (true, false));
        trial.desk.write().turn_panel(Panel::Sessions);
        assert_eq!(shown(), (false, false));
        trial.desk.write().turn_panel(Panel::Details);
        assert_eq!(shown(), (false, true));
    }

    #[test]
    fn a_new_page_has_no_details() {
        let trial = Trial::connected("rooms-new");
        let rooms = Rooms::of(&trial.desk.read(), 120);
        assert!(rooms.right == 0 && rooms.left > 0);
    }
}
