use super::*;

const LONG: Wishes = Wishes {
    model: 330.0,
    bulb: 30.0,
    bulb_grows: 70.0,
    mode_short: 49.0,
    mode_full: 184.0,
};

fn used(width: f32, wishes: &Wishes) -> f32 {
    let shares = Shares::new(width, wishes);
    let add = if width >= ROOM_TO_ADD { ADD + GAP } else { 0.0 };
    let mode = if shares.mode_text {
        wishes.mode_full
    } else {
        wishes.mode_short
    };
    let bulb = wishes.bulb + GAP;
    add + shares.left + mode + GAP + bulb + shares.model + 2.0 * GAP + HEIGHT
}

#[test]
fn nothing_in_the_row_covers_something_else() {
    for width in (200..900).step_by(10) {
        let width = width as f32;
        let shares = Shares::new(width, &LONG);
        assert!(shares.left >= 0.0, "{width}: {shares:?}");
        assert!((used(width, &LONG) - width).abs() < 0.01, "{width}");
        if shares.bulb_grows {
            let before = shares.left + shares.model;
            let open = shares.with_bulb(LONG.bulb_grows);
            assert!(open.left >= 0.0 && open.model > 0.0, "{width}: {open:?}");
            let taken = before - open.left - open.model;
            assert!((taken - LONG.bulb_grows).abs() < 0.01, "{width}");
        }
    }
}

#[test]
fn a_long_model_name_leaves_room_for_the_folder() {
    let shares = Shares::new(736.0, &LONG);
    assert_eq!(shares.model, MODEL_MOST);
    assert!(shares.mode_text && shares.bulb_grows);
    assert!(shares.left >= BRANCH_LEAST);
    let short = Wishes {
        model: 90.0,
        ..LONG
    };
    assert_eq!(Shares::new(736.0, &short).model, 90.0);
    assert!(!Shares::new(320.0, &LONG).mode_text);
}

#[test]
fn a_growing_bulb_takes_room_from_a_long_name_first() {
    let shares = Shares::new(736.0, &LONG);
    let left = shares.left;
    let open = shares.with_bulb(70.0);
    assert_eq!((open.model, open.left), (MODEL_MOST - 70.0, left));
    let short = Wishes {
        model: 90.0,
        ..LONG
    };
    let open = Shares::new(736.0, &short).with_bulb(70.0);
    assert_eq!((open.model, open.left), (90.0, left + 110.0 - 70.0));
}
