use super::*;

fn start(text: &str, folder: &TestFolder) -> Option<Running> {
    sandbox::is_possible().then(|| Running::start(text, folder.path(), Reach::Project).unwrap())
}

#[test]
fn one_that_is_stopped_says_so_and_ends_with_what_it_started() {
    let folder = TestFolder::new("commands-inside");
    let Some(running) = start(words::GRANDCHILD, &folder) else {
        return;
    };
    let beat = folder.path().join("beat.txt");
    let end = Instant::now() + PATIENCE;
    while !beat.exists() {
        assert!(Instant::now() < end, "{}", running.shortened(1000));
        std::thread::sleep(Duration::from_millis(5));
    }
    running.stop();
    let (status, _) = runtime().block_on(finish(&running));
    assert_eq!(status, ProcessStatus::Stopped);
    assert!(running.is_in_sandbox());
}

#[test]
fn a_server_nobody_could_open_is_noticed() {
    if sandbox::shares_localhost() {
        return;
    }
    let folder = TestFolder::new("commands-unseen");
    let text = "echo 'ready at http://localhost:3000/'; sleep 30";
    let Some(running) = start(text, &folder) else {
        return;
    };
    let wish = runtime().block_on(running.wishes());
    assert_eq!(wish.needs, Reach::Online);
    running.stop();
}
