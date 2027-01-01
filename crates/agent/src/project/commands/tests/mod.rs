mod in_sandbox;
#[cfg(not(target_os = "windows"))]
pub(crate) mod unix;
#[cfg(target_os = "windows")]
pub(crate) mod windows;

use std::fs;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use common::ProcessStatus;
use sandbox::Reach;
use tokio::runtime::{Builder, Runtime};
use tokio::time::{sleep, timeout};

use crate::fake::TestFolder;
use crate::project::commands::*;
#[cfg(not(target_os = "windows"))]
pub(crate) use unix as words;
#[cfg(target_os = "windows")]
pub(crate) use windows as words;

const PATIENCE: Duration = Duration::from_secs(30);

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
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
    let (status, output) = run(words::READ, &folder);
    assert_eq!(status, ProcessStatus::Exited(0), "{output}");
    assert_eq!(output, "ce faci, măi?");
    assert_eq!(run(words::QUOTES, &folder).1, "it's \"fine\"\ntwo words");
}

#[test]
fn a_list_at_the_end_is_written_whole() {
    let folder = TestFolder::new("commands-table");
    folder.write("first.txt", "");
    folder.write("second.txt", "");
    let (status, output) = run(words::TABLE, &folder);
    assert_eq!(status, ProcessStatus::Exited(0));
    assert!(
        output.contains("first.txt") && output.contains("second.txt"),
        "{output}"
    );
}

#[test]
fn each_step_of_a_chain_waits_for_the_one_before() {
    let folder = TestFolder::new("command-chain");
    let (status, output) = run(words::CHAIN, &folder);
    assert_eq!(status, ProcessStatus::Exited(0));
    let lines: Vec<&str> = output.lines().map(str::trim).collect();
    assert_eq!(lines, ["one", "three"]);
}

#[test]
fn a_failure_keeps_its_code() {
    let folder = TestFolder::new("commands-fail");
    let (status, output) = run(words::FAIL, &folder);
    assert_eq!((status, output.trim()), (ProcessStatus::Exited(3), "bad"));
    let (status, output) = run(words::READ_NOTHING, &folder);
    assert_eq!(status, ProcessStatus::Exited(1));
    assert!(output.contains("gone.txt"), "{output}");
}

#[test]
fn a_stopped_command_takes_everything_it_started_with_it() {
    let folder = TestFolder::new("commands-family");
    let running = Running::start(words::GRANDCHILD, folder.path(), Reach::Everything).unwrap();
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
    let text = "echo ready; sleep 60";
    runtime().block_on(async {
        let running = Running::start(text, folder.path(), Reach::Everything).unwrap();
        let owner = Owner {
            who: 0,
            nature: Nature::Server,
        };
        let id = commands.keep(text, running, owner);
        let look = commands.look(id).unwrap();
        assert_eq!(look.command, text);
        let running = look.running;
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
