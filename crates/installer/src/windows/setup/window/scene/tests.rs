use super::*;
use crate::Version;
use crate::windows::setup::steps::pages::{self, Wish};

#[test]
fn everything_has_room_and_is_found_where_it_is_drawn() {
    let fonts = Fonts::new().unwrap();
    let version = |text| Version::read(text);
    let long = "Windows couldn't write a file, because another program holds it. ".repeat(4);
    let name = "ferris-code";
    let pages = [
        pages::welcome(name, version("0.10.0").unwrap(), None),
        pages::welcome(name, version("0.10.0").unwrap(), version("0.9.12")),
        pages::is_open(name),
        pages::done(name, Wish::Install),
        pages::done(name, Wish::Uninstall),
        pages::failed(&long),
    ];
    for page in pages {
        let scene = Scene::new(&fonts, page).unwrap();
        for (place, button) in scene.buttons.iter().enumerate() {
            assert_eq!(scene.spot(button.at.center()), Some(Spot::Offer(place)));
            assert!(button.at.left + button.at.width <= WIDTH - MARGIN);
            assert!(
                button.at.top + BUTTON <= 0.62 * HEIGHT,
                "{}",
                scene.page.title
            );
        }
    }
}

#[test]
fn enter_alone_never_uninstalls() {
    let fonts = Fonts::new().unwrap();
    let version = |text| Version::read(text).unwrap();
    let page = |theirs| pages::welcome("ferris-code", version("0.2.0"), theirs);
    let mut scene = Scene::new(&fonts, page(None)).unwrap();
    assert_eq!(scene.chosen(), Some(0));
    let newer = page(Some(version("0.3.0")));
    scene.change(&fonts, newer, 1.0).unwrap();
    assert_eq!(scene.chosen(), None);
    scene.focus_next(false);
    assert_eq!(scene.chosen(), Some(0));
}

#[test]
fn it_cant_be_closed_at_work_and_tab_goes_around() {
    let fonts = Fonts::new().unwrap();
    let mut scene = Scene::new(&fonts, pages::done("ferris-code", Wish::Install)).unwrap();
    assert_eq!(scene.spot(CLOSE.center()), Some(Spot::Close));
    let mut seen = Vec::new();
    for back in [false, false, false, true] {
        scene.focus_next(back);
        seen.push(scene.focused.unwrap());
    }
    assert_eq!(seen, [0, 1, 0, 1]);
    let work = pages::at_work("ferris-code", Wish::Install);
    scene.change(&fonts, work, 1.0).unwrap();
    assert_eq!(scene.spot(CLOSE.center()), None);
    assert_eq!(scene.spot(HIDE.center()), Some(Spot::Hide));
    assert_eq!(scene.focused, None);
    assert_eq!(scene.chosen(), None);
}
