use agent::fake::{FakeModel, Reply, TestFolder};
use agent::provider::PlanSite;
use agent::web::ReleaseSite;
use common::{ClientRequest, Lookup, ReleaseInfo, ServerEvent};

use crate::sessions::tests::App;
use crate::storage::MemoryKeys;

fn told(app: &App, wanted: impl Fn(&ReleaseInfo) -> bool) -> ReleaseInfo {
    app.wait_for(|event| match event {
        ServerEvent::Releases(info) if wanted(&info) => Some(info),
        _ => None,
    })
}

#[test]
fn a_new_version_is_told_to_the_window_and_remembered() {
    let test = TestFolder::new("service-releases");
    let release = r#"{ "tag_name": "v999.1.0", "body": "Themes" }"#;
    let github = FakeModel::start(vec![Reply::status(200, release)]);
    let start = || {
        let site = ReleaseSite::at(github.address());
        let keys = MemoryKeys::default();
        App::start_with(test.path().into(), &keys, PlanSite::default(), Some(site))
    };

    let app = start();
    assert_eq!(app.welcome.releases.lookup, Lookup::Never);
    app.ask(ClientRequest::LookForRelease);
    told(&app, |info| info.lookup == Lookup::Running);
    let info = told(&app, |info| info.lookup == Lookup::Done);
    let newer = info.newer.unwrap();
    assert_eq!(
        (newer.version.as_str(), newer.notes.as_str()),
        ("999.1.0", "Themes")
    );
    app.ask(ClientRequest::WatchReleases(false));
    assert!(!told(&app, |_| true).watched);
    app.quit();

    let app = start();
    assert_eq!(app.welcome.releases.newer, Some(newer));
    assert!(!app.welcome.releases.watched);
    app.quit();
    assert_eq!(github.requests().len(), 1);
}
