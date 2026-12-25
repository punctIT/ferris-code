mod library;
mod page;
mod pane;
mod shape;

use std::ffi::{c_int, c_void};
use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::{Mutex, PoisonError};
use std::thread;

use crate::platform::web::webkit::helper::library::Library;
use crate::platform::web::webkit::helper::page::Page;
use crate::platform::web::webkit::orders::{Beginning, Order, Report};
use crate::platform::web::{News, Trouble};

static WAITING: Mutex<Vec<Option<Order>>> = Mutex::new(Vec::new());

#[derive(Clone, Copy)]
struct Address(usize);

fn tell(report: &Report) {
    let Ok(mut line) = serde_json::to_vec(report) else {
        return;
    };
    line.push(b'\n');
    let mut to = io::stdout().lock();
    let _ = to.write_all(&line).and_then(|()| to.flush());
}

fn put_in_line(library: &'static Library, page: Address, order: Option<Order>) {
    let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    waiting.push(order);
    drop(waiting);
    unsafe { (library.g_timeout_add)(0, follow_orders, page.0 as *mut c_void) };
}

unsafe extern "C" fn follow_orders(page: *mut c_void) -> c_int {
    let page: &'static Page = unsafe { &*page.cast::<Page>() };
    let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    let orders = std::mem::take(&mut *waiting);
    drop(waiting);
    for order in orders {
        match order {
            Some(order) => page.follow(order),
            None => page.close(),
        }
    }
    0
}

pub fn run() -> ExitCode {
    let mut line = String::new();
    let is_read = io::stdin().read_line(&mut line).is_ok();
    let beginning = is_read.then(|| serde_json::from_str::<Beginning>(&line).ok());
    let Some(beginning) = beginning.flatten() else {
        return ExitCode::FAILURE;
    };
    let page = Library::load().and_then(|library| Page::start(library, beginning));
    let page = match page {
        Ok(page) => page,
        Err(err) => {
            eprintln!("ferris-code: the browser can't start: {err}");
            tell(&Report::News(News::Broken(Trouble::NoEngine)));
            return ExitCode::FAILURE;
        }
    };
    let library = page.library;
    let address = Address(std::ptr::from_ref(page) as usize);
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(Result::ok) {
            if let Ok(order) = serde_json::from_str(&line) {
                put_in_line(library, address, Some(order));
            }
        }
        put_in_line(library, address, None);
    });
    unsafe { (library.gtk_main)() };
    ExitCode::SUCCESS
}
