use crate::mcp::tests::*;

#[test]
fn programs_of_every_age_are_understood() {
    let test = TestFolder::new("mcp-ages");
    test.write("app/a.txt", "");
    let folder = test.path().join("app");
    let ages: Vec<_> = ["modern", "legacy", "strict", "silent"]
        .into_iter()
        .map(|kind| {
            let folder = folder.clone();
            std::thread::spawn(move || {
                let scene = Scene::new(Some(folder), pretended(kind), Allowance::Given);
                assert!(matches!(scene.started(), State::Ready(_)), "{kind}");
                assert_eq!(scene.names(), TOOLS, "{kind}");
                let found = scene.call("find_note", &json!({ "text": "măr" }));
                assert_eq!(found, said("Found: măr in app here"), "{kind}");
                let about = scene.servers.about();
                assert_eq!(about.is_some(), kind == "modern", "{kind}");
                let empty = scene.call("add_note", &json!({})).unwrap();
                assert!(empty.failed && empty.text.contains("needs a text"));
            })
        })
        .collect();
    for age in ages {
        age.join().unwrap();
    }
}

#[test]
fn a_server_that_learns_or_stops_is_noticed() {
    let scene = Scene::new(None, pretended("legacy"), Allowance::Given);
    scene.started();
    assert_eq!(scene.call("learn", &json!({})), said("Learned"));
    scene.settled(|state| matches!(state, State::Ready(ready) if ready.tools.len() == 6));
    assert!(scene.names().contains(&"shout".to_owned()));
    let end = scene.call("crash", &json!({})).unwrap_err();
    let Problem::Closed(words) = &end else {
        panic!("not closed: {end:?}");
    };
    assert_eq!(
        words[..],
        ["cannot find the settings, going on without them"]
    );
    scene.settled(|state| matches!(state, State::Resting));
    assert!(scene.names().is_empty());
    assert!(matches!(scene.started(), State::Ready(_)));
}

#[test]
fn a_program_that_fails_says_why() {
    let scene = Scene::new(None, pretended("broken"), Allowance::Given);
    let State::Failed { why, words } = scene.started() else {
        panic!("it can't be ready");
    };
    assert_eq!(why, "It stopped by itself.");
    assert_eq!(words, ["cannot find the settings, going on without them"]);
    let missing = Place::Program {
        command: "no-such-program".into(),
        args: Vec::new(),
        env: BTreeMap::new(),
    };
    let scene = Scene::new(None, missing, Allowance::Given);
    let state = scene.started();
    assert!(
        matches!(&state, State::Failed { why, .. } if why == "no-such-program isn't installed on this computer.")
    );
}

#[test]
fn nothing_starts_without_a_yes() {
    let scene = Scene::new(None, pretended("modern"), Allowance::Wanted);
    let server = scene.server();
    server.start();
    assert!(matches!(server.state(), State::Resting) && server.has_to_ask());
    server.refuse_for_now();
    assert!(!server.has_to_ask());
    server.allow_for_now();
    assert!(matches!(scene.started(), State::Ready(_)));
    let same = wanted(pretended("modern"), Allowance::Wanted);
    scene.servers.update(vec![same]);
    assert!(matches!(server.state(), State::Ready(_)));
    let off = wanted(pretended("modern"), Allowance::Off);
    scene.servers.update(vec![off]);
    assert!(matches!(server.state(), State::Resting));
    server.start();
    assert!(matches!(server.state(), State::Resting));
    assert!(scene.told.load(Ordering::SeqCst) >= 4);
}

#[test]
fn a_changed_server_takes_the_place_of_the_old_one() {
    let scene = Scene::new(None, pretended("modern"), Allowance::Given);
    let old = scene.server();
    scene.started();
    let other = wanted(pretended("legacy"), Allowance::Given);
    scene.servers.update(vec![other]);
    assert!(matches!(old.state(), State::Resting));
    assert!(!Arc::ptr_eq(&old, &scene.server()));
    scene.servers.update(Vec::new());
    assert!(scene.servers.all().is_empty());
}
