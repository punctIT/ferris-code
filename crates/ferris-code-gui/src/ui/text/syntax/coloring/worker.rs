use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, OnceLock, PoisonError};
use std::time::Duration;

use eframe::egui::{Context, ViewportId};

use crate::ui::text::syntax::coloring::painter::Painter;
use crate::ui::text::syntax::coloring::{Lines, Order, cache};

static ORDERS: OnceLock<Sender<Order>> = OnceLock::new();
static DONE: Condvar = Condvar::new();
const PATIENCE: Duration = Duration::from_millis(6);
const REST_AFTER: Duration = Duration::from_secs(60);

pub fn install(ctx: &Context) {
    let (orders, queue) = mpsc::channel();
    let ctx = ctx.clone();
    let wake = move || ctx.request_repaint_of(ViewportId::ROOT);
    let worker = std::thread::Builder::new().name("code colors".into());
    let started = worker.spawn(move || work(&queue, REST_AFTER, &wake));
    if started.is_ok() {
        let _ = ORDERS.set(orders);
    }
}

pub(super) fn color(key: u64, order: impl FnOnce() -> Order) -> Lines {
    let Some(orders) = ORDERS.get() else {
        return at_once(&order());
    };
    let mut cache = cache::lock();
    if !cache.asked.insert(key) {
        return Arc::default();
    }
    let is_free = cache.asked.len() == 1;
    let order = order();
    if let Err(order) = orders.send(order) {
        cache.asked.remove(&key);
        drop(cache);
        return at_once(&order.0);
    }
    if is_free {
        cache.awaited = Some(key);
        let waits = DONE.wait_timeout_while(cache, PATIENCE, |cache| !cache.has(key));
        cache = waits.unwrap_or_else(PoisonError::into_inner).0;
        cache.awaited = None;
    }
    cache.get(key).unwrap_or_default()
}

fn at_once(order: &Order) -> Lines {
    let (lines, _) = Painter::default().color(order);
    cache::lock().put(order.key, lines.clone(), None);
    lines
}

pub(super) fn work(queue: &Receiver<Order>, rest_after: Duration, wake: &dyn Fn()) {
    let mut painter = Painter::default();
    loop {
        let order = if painter.is_rested() {
            queue.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            queue.recv_timeout(rest_after)
        };
        match order {
            Ok(order) => {
                let (lines, older) = painter.color(&order);
                let mut cache = cache::lock();
                cache.asked.remove(&order.key);
                cache.put(order.key, lines, older);
                let is_awaited = cache.awaited == Some(order.key);
                drop(cache);
                DONE.notify_all();
                if !is_awaited {
                    wake();
                }
            }
            Err(RecvTimeoutError::Timeout) => painter = Painter::default(),
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
