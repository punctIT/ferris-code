use serde_json::json;

use super::*;
use crate::state::side_panels::studio::stage::Side;

#[test]
fn what_the_board_says_is_understood() {
    let heard = |said: serde_json::Value| {
        let written = json!({"page": HOME, "edition": 3, "said": said});
        serde_json::from_value::<Heard>(written).map(|heard| heard.said)
    };
    let known = [
        (json!("Ready"), Said::Ready),
        (json!("Undone"), Said::Undone),
        (json!({"Moved": [4, -5]}), Said::Moved([4, -5])),
        (json!({"Picked": 7}), Said::Picked(7)),
        (json!({"Fitted": "Phone"}), Said::Fitted(Screen::Phone)),
        (
            json!({"Removed": {"part": 2, "looks": []}}),
            Said::Changed(removed(2)),
        ),
        (
            json!({"Written": {"part": 1, "html": "Hi", "looks": []}}),
            Said::Changed(written(1, "Hi")),
        ),
        (
            json!({"Styled": [{"part": 1, "rules": [["width", "9px"]]}]}),
            Said::Changed(styled(1, &[("width", "9px")])),
        ),
    ];
    for (written, said) in known {
        assert_eq!(heard(written).unwrap(), said);
    }
    assert!(heard(json!({"Styled": 1})).is_err());
    let habits = json!({"adjusts": true, "side": "right", "hidden": true});
    let arranged = Habits {
        adjusts: true,
        side: Side::Right,
        hidden: true,
    };
    let said = heard(json!({"Arranged": habits.clone()})).unwrap();
    assert_eq!(said, Said::Arranged(arranged));
    assert_eq!(serde_json::to_value(arranged).unwrap(), habits);
    let alone = json!({"page": null, "said": "Escaped"});
    let alone: Heard = serde_json::from_value(alone).unwrap();
    assert_eq!((alone.page, alone.edition), (None, None));
}

#[test]
fn the_board_understands_what_it_is_told() {
    let told = |order| {
        let page = Some(HOME.to_owned());
        serde_json::to_value(Told { page, order }).unwrap()["order"].clone()
    };
    assert_eq!(told(Order::GoTo), json!("GoTo"));
    assert_eq!(told(Order::Hold(Tool::Try)), json!({"Hold": "Try"}));
    let show = Order::Show {
        html: "a".into(),
        width: 390,
        part: None,
        edition: 2,
    };
    let expected = json!({"Show": {"html": "a", "width": 390, "part": null, "edition": 2}});
    assert_eq!(told(show), expected);
}
