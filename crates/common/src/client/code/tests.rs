use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use crate::client::code::painter::Painter;
use crate::client::code::*;

const COLORS: CodeColors = CodeColors {
    text: [1; 3],
    comment: [2; 3],
    string: [3; 3],
    number: [4; 3],
    keyword: [5; 3],
    operator: [6; 3],
    name: [7; 3],
    function: [8; 3],
    added: [9; 3],
    removed: [10; 3],
    raw: [11; 3],
};

const PYTHON: &str = "import os\n\nclass Store:\n    \"\"\"Keeps things.\n\n    In a file.\"\"\"\n    def load(self, name):  # reads\n        return f\"{name}: {os.name}\"\n\nprint(Store().load('é'), 42)";

fn colors(lang: &str, code: &str) -> Vec<(String, Rgb)> {
    let spans = lines(lang, code.lines(), &COLORS);
    code.lines()
        .zip(spans.iter())
        .flat_map(|(line, spans)| {
            spans
                .iter()
                .map(move |s| (line[s.start as usize..s.end as usize].to_owned(), s.color))
        })
        .collect()
}

fn color_of(found: &[(String, Rgb)], text: &str) -> Option<Rgb> {
    found
        .iter()
        .find(|(t, _)| t.trim() == text)
        .map(|(_, c)| *c)
}

fn order(key: u64, lang: &str, text: &str) -> Order {
    Order::new(key, lang, text.split('\n'), &COLORS)
}

#[test]
fn colors_rust() {
    let found = colors(
        "rust",
        "fn main() {\n    let s = \"hi\"; // note\n    println!(\"{s}\", 42);\n}",
    );
    assert_eq!(color_of(&found, "fn"), Some(COLORS.keyword));
    assert_eq!(color_of(&found, "main"), Some(COLORS.function));
    assert_eq!(color_of(&found, "// note"), Some(COLORS.comment));
    assert_eq!(color_of(&found, "42"), Some(COLORS.number));
}

#[test]
fn covers_every_byte() {
    let spans = lines("python", PYTHON.lines(), &COLORS);
    assert_eq!(spans.len(), PYTHON.lines().count());
    for (line, spans) in PYTHON.lines().zip(spans.iter()) {
        let covered: u32 = spans.iter().map(|s| s.end - s.start).sum();
        assert_eq!(covered as usize, line.len());
    }
}

#[test]
fn unknown_language_is_plain() {
    let spans = lines("no-such-language", ["a b c"], &COLORS);
    let plain = Span {
        start: 0,
        end: 5,
        color: COLORS.text,
        italic: false,
    };
    assert_eq!(spans[0][..], [plain]);
}

#[test]
fn a_text_that_grows_gets_the_same_colors_as_one_that_came_whole() {
    let mut painter = Painter::default();
    let mut last = Arc::default();
    let mut before = "";
    let ends = PYTHON.char_indices().map(|(at, _)| at).skip(1);
    for (key, end) in ends.chain([PYTHON.len()]).enumerate() {
        let key = key as u64 + 1;
        let (colored, older) = painter.color(&order(key, "python", &PYTHON[..end]));
        let has_whole_line = before.contains('\n');
        assert_eq!(older, has_whole_line.then_some(key - 1), "at {end}");
        last = colored;
        before = &PYTHON[..end];
    }
    let (whole, older) = Painter::default().color(&order(1, "python", PYTHON));
    assert_eq!((whole, older), (last, None));
}

#[test]
fn another_text_language_or_theme_begins_again() {
    let mut painter = Painter::default();
    painter.color(&order(1, "python", "a = 1\nb = 2\nc"));
    let light = CodeColors {
        text: [255; 3],
        ..COLORS
    };
    let others = [
        ("python", "a = 1\nb = 3\nc", COLORS),
        ("ruby", "a = 1\nb = 2\nc = 3", COLORS),
        ("python", "a = 1\nb = 2\nc = 3", light),
    ];
    for (key, (lang, text, colors)) in others.into_iter().enumerate() {
        let mut order = order(key as u64 + 2, lang, text);
        order.colors = colors;
        assert_eq!(painter.color(&order).1, None, "{lang} {text}");
    }
}

#[test]
fn the_worker_answers_rests_and_goes_on() {
    let (orders, queue) = mpsc::channel();
    let (key, later) = (u64::MAX - 1, u64::MAX - 2);
    let woken = Arc::new(AtomicUsize::new(0));
    let count = woken.clone();
    let worker = std::thread::spawn(move || {
        worker::work(&queue, Duration::from_millis(1), &|| {
            count.fetch_add(1, Ordering::Relaxed);
        });
    });
    orders.send(order(key, "python", PYTHON)).unwrap();
    while !cache::lock().has(key) {
        std::thread::yield_now();
    }
    std::thread::sleep(Duration::from_millis(30));
    let grown = format!("{PYTHON}\nx = 1");
    orders.send(order(later, "python", &grown)).unwrap();
    drop(orders);
    worker.join().unwrap();
    assert_eq!(woken.load(Ordering::Relaxed), 2);
    let whole = Painter::default().color(&order(1, "python", &grown)).0;
    let mut cache = cache::lock();
    assert_eq!(cache.get(later), Some(whole));
    assert!(cache.has(key), "a text from before the rest stays known");
}
