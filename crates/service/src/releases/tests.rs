use agent::fake::TestFolder;

use super::*;

fn release(version: &str) -> Release {
    Release {
        version: version.into(),
        notes: "New".into(),
        page: "https://github.com/".into(),
    }
}

fn load(test: &TestFolder) -> Releases {
    let site = ReleaseSite::at("http://127.0.0.1:1/latest".into());
    Releases::load(Some(test.path()), Some(site))
}

fn waits(releases: &Releases) -> Duration {
    let next = releases.next_look().unwrap();
    next.saturating_duration_since(Instant::now())
}

#[test]
fn it_looks_once_a_day_and_remembers_what_it_found() {
    let test = TestFolder::new("releases-daily");
    let mut releases = load(&test);
    assert_eq!(releases.info().lookup, Lookup::Never);
    assert!(waits(&releases) <= AFTER_THE_START);
    assert!(releases.look().is_some());
    assert!(releases.look().is_none() && releases.next_look().is_none());

    releases.looked(Ok(Some(release("999.0.0"))));
    assert_eq!(releases.info().newer, Some(release("999.0.0")));
    assert!(waits(&releases) > A_DAY / 2);

    let again = load(&test);
    assert_eq!(again.info(), releases.info());
    assert!(waits(&again) > A_DAY / 2);
}

#[test]
fn the_version_in_use_is_not_news() {
    let test = TestFolder::new("releases-same");
    let mut releases = load(&test);
    for same_or_older in [THIS, "0.0.1", "nightly"] {
        releases.looked(Ok(Some(release(same_or_older))));
        assert_eq!(releases.info().newer, None, "{same_or_older}");
    }
}

#[test]
fn without_internet_it_tries_again_later_and_keeps_what_it_knew() {
    let test = TestFolder::new("releases-offline");
    let mut releases = load(&test);
    releases.looked(Ok(Some(release("999.0.0"))));
    releases.looked(Err("GitHub can't be reached.".into()));
    let info = releases.info();
    assert_eq!(
        info.lookup,
        Lookup::Failed("GitHub can't be reached.".into())
    );
    assert!(info.newer.is_some());
    assert!(waits(&releases) <= AN_HOUR);
}

#[test]
fn it_never_looks_by_itself_once_the_user_says_so() {
    let test = TestFolder::new("releases-off");
    load(&test).watch(false);
    let mut releases = load(&test);
    assert!(!releases.info().watched);
    assert_eq!(releases.next_look(), None);
    assert!(releases.look().is_some(), "but the button still works");
}
