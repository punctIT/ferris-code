use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::mem;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde::Serialize;

use crate::platform::web::webkit::graphics::{WITHOUT_SHARED_BUFFERS, can_share_buffers};
use crate::platform::web::webkit::orders::{Beginning, Order, ROLE, Report};
use crate::platform::web::{News, Trouble};

const LOOKS_TO_CLOSE: u32 = 40;
const NEXT_LOOK: Duration = Duration::from_millis(50);

#[derive(Default)]
struct Known {
    news: Vec<News>,
    has_content: bool,
    has_focus: bool,
    is_heard: bool,
}

pub struct Wire {
    orders: Sender<Order>,
    known: Arc<Mutex<Known>>,
}

fn helper() -> io::Result<Command> {
    let mut command = Command::new(env::current_exe()?);
    command
        .arg(ROLE)
        .env("GDK_BACKEND", "x11")
        .env("GDK_SCALE", "1")
        .env("GDK_DPI_SCALE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    if !can_share_buffers() {
        command.env(WITHOUT_SHARED_BUFFERS, "1");
    }
    Ok(command)
}

fn write(to: &mut ChildStdin, what: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(what)?;
    line.push(b'\n');
    to.write_all(&line)
}

fn close(mut helper: Child) {
    for _ in 0..LOOKS_TO_CLOSE {
        if !matches!(helper.try_wait(), Ok(None)) {
            return;
        }
        thread::sleep(NEXT_LOOK);
    }
    let _ = helper.kill();
    let _ = helper.wait();
}

fn send_orders(
    orders: &Receiver<Order>,
    beginning: &Beginning,
    mut to: ChildStdin,
) -> io::Result<()> {
    write(&mut to, beginning)?;
    for order in orders {
        write(&mut to, &order)?;
    }
    Ok(())
}

fn known(shared: &Mutex<Known>) -> MutexGuard<'_, Known> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn hear(from: ChildStdout, shared: &Mutex<Known>, wake: &dyn Fn()) {
    for line in BufReader::new(from).lines().map_while(Result::ok) {
        let Ok(report) = serde_json::from_str(&line) else {
            continue;
        };
        let mut known = known(shared);
        match report {
            Report::News(news) => known.news.push(news),
            Report::HasContent => known.has_content = true,
            Report::Focus(has) => known.has_focus = has,
            Report::Heard(is) => known.is_heard = is,
        }
        drop(known);
        wake();
    }
    known(shared).news.push(News::Broken(Trouble::Stopped));
    wake();
}

impl Wire {
    pub fn open(beginning: Beginning, wake: Box<dyn Fn() + Send>) -> io::Result<Self> {
        let mut helper = helper()?.spawn()?;
        let known = Arc::new(Mutex::new(Known::default()));
        let (orders, waiting) = mpsc::channel();
        if let Some(from) = helper.stdout.take() {
            let known = known.clone();
            thread::spawn(move || hear(from, &known, &*wake));
        }
        thread::spawn(move || {
            if let Some(to) = helper.stdin.take() {
                let _ = send_orders(&waiting, &beginning, to);
            }
            close(helper);
        });
        Ok(Self { orders, known })
    }

    pub fn send(&self, order: Order) {
        let _ = self.orders.send(order);
    }

    pub fn news(&self) -> Vec<News> {
        mem::take(&mut known(&self.known).news)
    }

    pub fn has_content(&self) -> bool {
        known(&self.known).has_content
    }

    pub fn has_focus(&self) -> bool {
        known(&self.known).has_focus
    }

    pub fn is_heard(&self) -> bool {
        known(&self.known).is_heard
    }
}
