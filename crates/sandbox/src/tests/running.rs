use std::io::{self, Read};
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle, sleep};
use std::time::{Duration, Instant};

use crate::tests::PATIENCE;
use crate::{Family, Reach, Room, Wish, set_apart, start};

const MOMENT: Duration = Duration::from_millis(5);
const TIME_TO_FALL_SILENT: Duration = Duration::from_secs(2);

pub struct Running {
    room: Room,
    family: Mutex<Option<Family>>,
    output: Arc<Mutex<Vec<u8>>>,
    listening: JoinHandle<()>,
    waiting: JoinHandle<io::Result<i32>>,
}

#[cfg(target_os = "windows")]
pub fn shell(text: &str) -> Command {
    let system = std::env::var("SystemRoot").unwrap();
    let mut shell = Command::new(format!(
        r"{system}\System32\WindowsPowerShell\v1.0\powershell.exe"
    ));
    let before = "$ProgressPreference = 'SilentlyContinue'; $OutputEncoding = [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)";
    let after = "$Host.SetShouldExit($(if ($?) { 0 } elseif ($null -ne $LASTEXITCODE) { $LASTEXITCODE } else { 1 }))";
    shell.args(["-NoLogo", "-NoProfile", "-NonInteractive"]);
    shell.args(["-ExecutionPolicy", "RemoteSigned", "-Command"]);
    shell.arg(format!("{before}\n{text}\n{after}"));
    shell
}

#[cfg(not(target_os = "windows"))]
pub fn shell(text: &str) -> Command {
    let mut shell = Command::new("/bin/bash");
    shell.args(["-c", text]);
    shell
}

impl Running {
    pub fn start(text: &str, folder: &Path, reach: Reach) -> io::Result<Self> {
        let (mut reader, writer) = io::pipe()?;
        let mut command = shell(text);
        command.current_dir(folder).env("NO_COLOR", "1");
        set_apart(&mut command);
        let (mut locked, family, room) = start(command, folder, reach, &writer)?;
        drop(writer);
        let output = Arc::new(Mutex::new(Vec::new()));
        let heard = output.clone();
        let listening = thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(size @ 1..) = reader.read(&mut bytes) {
                heard.lock().unwrap().extend_from_slice(&bytes[..size]);
            }
        });
        Ok(Self {
            room,
            family: Mutex::new(Some(family)),
            output,
            listening,
            waiting: thread::spawn(move || locked.wait()),
        })
    }

    fn output(&self) -> String {
        let output = self.output.lock().unwrap();
        let text = String::from_utf8_lossy(&output).replace("\r\n", "\n");
        text.trim_end().to_owned()
    }

    pub fn until_it_writes(&self) {
        let end = Instant::now() + PATIENCE;
        while self.output().is_empty() {
            assert!(Instant::now() < end, "it wrote nothing");
            sleep(MOMENT);
        }
    }

    pub fn is_running(&self) -> bool {
        !self.waiting.is_finished()
    }

    pub fn wish(&self) -> Option<Wish> {
        self.room.wish(self.family.lock().unwrap().as_ref()?)
    }

    pub fn let_online(&self) -> bool {
        let family = self.family.lock().unwrap();
        family
            .as_ref()
            .is_some_and(|family| self.room.let_online(family))
    }

    pub fn stop(&self) {
        self.family.lock().unwrap().take();
    }

    pub fn falls_silent(&self) -> bool {
        let end = Instant::now() + TIME_TO_FALL_SILENT;
        while !self.listening.is_finished() && Instant::now() < end {
            sleep(MOMENT);
        }
        self.listening.is_finished()
    }

    pub fn finish(self) -> (i32, String) {
        let end = Instant::now() + PATIENCE;
        while self.is_running() {
            assert!(
                Instant::now() < end,
                "the command never ended: {}",
                self.output()
            );
            sleep(MOMENT);
        }
        self.stop();
        self.falls_silent();
        let output = self.output();
        (self.waiting.join().unwrap().unwrap(), output)
    }
}
