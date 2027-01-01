use super::*;

#[test]
fn a_page_out_of_sight_rests_more_and_more() {
    let after = |seconds| due(Duration::from_secs(seconds));
    let wait = |seconds| Some(Duration::from_secs(seconds));
    assert_eq!(after(0), (Rest::None, wait(5)));
    assert_eq!(after(5), (Rest::Light, wait(25)));
    assert_eq!(after(29), (Rest::Light, wait(1)));
    assert_eq!(after(30), (Rest::Deep, wait(570)));
    assert_eq!(after(600), (Rest::Over, None));
    assert_eq!(after(9_000), (Rest::Over, None));
}

#[test]
fn places_are_in_whole_pixels() {
    let rect = Rect::from_min_max(egui::pos2(10.2, 0.0), egui::pos2(100.5, 50.0));
    let area = pixels(rect, 1.5);
    assert_eq!((area.left, area.top), (15, 0));
    assert_eq!((area.right, area.bottom), (151, 75));
}
