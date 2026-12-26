use super::*;

#[test]
fn what_is_moved_sized_and_written_is_in_the_file() {
    let mut design = design();
    design.edit(0.0, styled(1, &[("translate", "12px -4px")]));
    design.edit(0.1, styled(1, &[("width", "300px"), ("translate", "")]));
    design.edit(0.2, written(1, "A &lt; <b>B</b>"));
    let title = "<h1 style=\"width: 300px\">A &lt; <b>B</b></h1>";
    assert!(design.text.starts_with(&format!("<main>{title}\n<p")));
    design.edit(0.3, styled(99, &[("width", "1px")]));
    design.edit(0.4, written(99, "x"));
    assert!(design.text.starts_with(&format!("<main>{title}\n<p")));
}

#[test]
fn a_page_is_shown_anew_only_when_its_parts_are_others() {
    let mut design = design();
    design.chosen = Some(1);
    design.edit(0.0, styled(1, &[("color", "red")]));
    design.edit(0.1, written(1, "Bye"));
    design.rest();
    assert_eq!(design.show(), None);
    design.edit(0.2, written(1, "Bye<br>now"));
    assert_eq!(design.show(), None);
    design.rest();
    let Some(Order::Show { part, edition, .. }) = design.show() else {
        panic!("the page has a new part");
    };
    assert_eq!((part, edition), (Some(1), 2));
    assert!(!design.is_seen_in(Some(1)) && design.is_seen_in(Some(2)));
}

#[test]
fn parts_are_copied_added_and_removed() {
    let mut design = design();
    let copied = look(3, &[("translate", "20px 20px")]);
    design.edit(0.0, Edit::Copied(copied));
    let copy = "<p>Two</p><p style=\"translate: 20px 20px\">Two</p></main>";
    assert!(design.text.ends_with(copy));
    assert_eq!(design.chosen, Some(4));
    design.edit(0.1, removed(4));
    assert_eq!((design.text.as_str(), design.chosen), (PAGE, None));
    design.edit(0.2, Edit::Added("<p>New</p>".into()));
    assert_eq!(design.text, format!("{PAGE}<p>New</p>"));
    assert_eq!(design.chosen, Some(4));
}

#[test]
fn a_part_goes_before_or_after_another() {
    let place = |design: &mut Design, part, beside, after| {
        let rules = vec![("translate".to_owned(), String::new())];
        let placed = Edit::Placed {
            part,
            beside,
            after,
            rules,
        };
        design.edit(0.0, placed);
    };
    let mut design = design();
    design.edit(0.0, styled(3, &[("translate", "1px 1px")]));
    place(&mut design, 3, 1, false);
    let first = "<main><p>Two</p><h1>Hello</h1>\n<p class=\"a\">One</p>\n</main>";
    assert_eq!((design.text.as_str(), design.chosen), (first, Some(1)));
    place(&mut design, 1, 3, true);
    let last = "<main><h1>Hello</h1>\n<p class=\"a\">One</p><p>Two</p>\n</main>";
    assert_eq!((design.text.as_str(), design.chosen), (last, Some(3)));
    place(&mut design, 0, 2, true);
    place(&mut design, 1, 99, true);
    assert_eq!(design.text, last);
}

#[test]
fn what_stays_in_its_place_is_one_step() {
    let mut design = design();
    let looks = vec![
        look(2, &[("translate", "0px 40px")]),
        look(3, &[("translate", "0px 60px")]),
    ];
    design.edit(0.0, Edit::Removed { part: 1, looks });
    let after = "<main>\n<p class=\"a\" style=\"translate: 0px 40px\">One</p>\n<p style=\"translate: 0px 60px\">Two</p></main>";
    assert_eq!(design.text, after);
    design.step(0.1, true);
    assert_eq!(design.text, PAGE);
    assert_eq!(design.can_go(), (false, true));
}

#[test]
fn steps_are_taken_back_and_again() {
    let mut design = design();
    for (now, words) in [(0.0, "H"), (0.2, "Hi"), (3.0, "Hi!")] {
        design.edit(now, written(1, words));
    }
    design.chosen = Some(1);
    assert_eq!(design.can_go(), (true, false));
    design.step(4.0, true);
    assert!(design.text.contains("<h1>Hi</h1>"));
    assert_eq!(design.chosen, Some(1));
    design.step(4.1, true);
    assert_eq!(design.text, PAGE);
    assert_eq!(design.can_go(), (false, true));
    design.step(4.2, false);
    design.step(4.3, false);
    assert!(design.text.contains("<h1>Hi!</h1>"));
    design.step(4.4, true);
    design.edit(4.5, removed(1));
    assert_eq!(design.can_go(), (true, false));
}

#[test]
fn a_page_changed_by_the_agent_is_shown_anew() {
    let mut design = design();
    design.edit(0.0, written(1, "Mine"));
    assert_eq!(design.save_in(0.1), Some(0.300_000_000_000_000_04));
    let (mine, version) = design.save(0.5);
    assert_eq!(version, 1);
    assert!(!design.is_saved());
    design.edit(3.0, written(1, "Mine too"));
    assert_eq!(design.save_in(3.5), Some(2.0));
    assert_eq!(design.save(5.5), (mine.clone(), 1));
    assert!(!design.follow(2, &mine));
    assert!(design.text.contains("Mine too") && !design.is_saved());
    let (mine, version) = design.save(5.6);
    assert_eq!((mine.contains("Mine too"), version), (true, 2));
    assert!(!design.follow(3, &mine));
    assert!(design.is_saved() && design.can_go().0);
    assert_eq!(design.show(), None);
    design.chosen = Some(1);
    assert!(design.follow(4, "<p>From the agent</p>"));
    assert!(design.chosen.is_none() && !design.can_go().0);
    assert!(design.show().is_some());
}

#[test]
fn the_agent_is_told_which_part_is_meant() {
    let design = design();
    let told = |part| design.about(HOME, part);
    let expected = "In `designs/home.html`, change the <h1> \"Hello\": ";
    assert_eq!(told(1).as_deref(), Some(expected));
    assert_eq!(told(99), None);
}

#[test]
fn a_page_can_be_seen_on_another_screen() {
    let mut design = Design::default();
    design.follow(1, "<meta name=viewport content='width=390'><p>a");
    assert_eq!(design.width(), 390);
    design.fit(Screen::Tablet);
    assert_eq!(design.width(), 820);
    design.fit(Screen::Phone);
    assert_eq!(design.width(), 390);
}
