use std::fs;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use common::ProcessStatus;
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

use crate::fake::TestFolder;
use crate::project::commands::*;

const PATIENCE: Duration = Duration::from_secs(30);

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn choose(windows: &'static str, others: &'static str) -> &'static str {
    if cfg!(windows) { windows } else { others }
}

async fn finish(running: &Running) -> (ProcessStatus, String) {
    let ended = timeout(PATIENCE, running.ended()).await;
    ended.expect("the command never ended");
    (running.status(), running.shortened(10_000))
}

fn run(text: &str, folder: &TestFolder) -> (ProcessStatus, String) {
    let running = Running::start(text, folder.path(), Reach::Everything).unwrap();
    runtime().block_on(finish(&running))
}

#[test]
fn a_command_runs_in_the_folder_and_says_how_it_ended() {
    let folder = TestFolder::new("commands-run");
    folder.write("a.txt", "ce faci, măi?");
    let read = choose("Get-Content -Encoding UTF8 a.txt", "cat a.txt");
    let (status, output) = run(read, &folder);
    assert_eq!(status, ProcessStatus::Exited(0), "{output}");
    assert_eq!(output, "ce faci, măi?");
    let quotes = choose(
        "Write-Output \"it's `\"fine`\"\"\nWrite-Output 'two words'",
        "echo \"it's \\\"fine\\\"\"\necho 'two words'",
    );
    assert_eq!(run(quotes, &folder).1, "it's \"fine\"\ntwo words");
}

#[test]
fn a_failure_keeps_its_code() {
    let folder = TestFolder::new("commands-fail");
    let native = choose("cmd /c \"echo bad & exit 3\"", "echo bad; exit 3");
    let (status, output) = run(native, &folder);
    assert_eq!((status, output.trim()), (ProcessStatus::Exited(3), "bad"));
    let missing = choose("Get-Content gone.txt", "cat gone.txt");
    let (status, output) = run(missing, &folder);
    assert_eq!(status, ProcessStatus::Exited(1));
    assert!(output.contains("gone.txt"), "{output}");
}

#[test]
fn a_stopped_command_takes_everything_it_started_with_it() {
    let folder = TestFolder::new("commands-family");
    let grandchild = choose(
        "cmd /c \"for /l %i in (1,1,100000) do @(echo x>>beat.txt & ping -n 1 -w 1 127.0.0.1 >nul)\"",
        "sh -c 'while true; do echo x >> beat.txt; sleep 0.02; done' & wait",
    );
    let running = Running::start(grandchild, folder.path(), Reach::Everything).unwrap();
    let beat = folder.path().join("beat.txt");
    let end = Instant::now() + PATIENCE;
    while !beat.exists() {
        assert!(Instant::now() < end, "{}", running.shortened(1000));
        std::thread::sleep(Duration::from_millis(5));
    }
    running.stop();
    let (status, _) = runtime().block_on(finish(&running));
    assert_eq!(status, ProcessStatus::Stopped);
    let size = || fs::metadata(&beat).unwrap().len();
    let before = size();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(size(), before);
}

#[test]
fn a_command_in_the_background_tells_what_it_writes() {
    let folder = TestFolder::new("commands-background");
    let (tell, told) = mpsc::channel();
    let commands = Commands::new(move |process| {
        let _ = tell.send(process);
    });
    let text = choose("Write-Output ready; Start-Sleep 60", "echo ready; sleep 60");
    runtime().block_on(async {
        let running = Running::start(text, folder.path(), Reach::Everything).unwrap();
        let id = commands.keep(text, running);
        let (command, running) = commands.find(id).unwrap();
        assert_eq!(command, text);
        let mut news = running.news();
        while running.last_lines(1).is_empty() {
            timeout(PATIENCE, news.changed()).await.unwrap().unwrap();
        }
        assert_eq!(commands.list()[0].output, ["ready"]);
        assert!(commands.has_room());
        commands.stop_all();
        finish(&running).await;
        let end = Instant::now() + PATIENCE;
        let mut last = None;
        while last != Some(ProcessStatus::Stopped) {
            assert!(Instant::now() < end);
            last = told.try_iter().last().map(|p| p.status).or(last);
            sleep(Duration::from_millis(5)).await;
        }
    });
}
