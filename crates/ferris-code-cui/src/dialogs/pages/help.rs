use crate::desk::{Command, Desk};
use crate::dialogs::pages::heading;
use crate::look::{colors, ink};
use crate::text::{Row, Run};

const KEYS: [(&str, &str); 15] = [
    ("Enter", "Send the message"),
    (
        "Shift+Enter, Alt+Enter",
        "Start a new line. A \\ at the end of the line does it too",
    ),
    ("Esc", "Stop the agent, or go back"),
    ("F6", "Go to your chats, or back to your code"),
    ("Shift+Tab", "Change what the agent asks you about"),
    ("Up, Down", "In an empty box: messages you sent before"),
    ("PageUp, PageDown", "Move through the conversation"),
    ("Ctrl+Home, Ctrl+End", "Go to its start or to its end"),
    ("Tab", "Go to the next panel"),
    ("Ctrl+T", "Show or hide what the model thinks"),
    (
        "Ctrl+C",
        "Copy what is selected, clear the box, or close the app",
    ),
    (
        "Ctrl+V",
        "Paste. The path of a picture attaches the picture",
    ),
    ("Click", "Open what is under the mouse"),
    ("Drag", "Copy text, or move the edge of a panel"),
    ("Ctrl+Q", "Close the app"),
];
const NAMES: usize = 25;

pub fn rows(_: &Desk, _: usize) -> Vec<Row> {
    let mut rows = vec![heading("Keys")];
    rows.extend(KEYS.map(|(keys, about)| row(keys, about)));
    rows.extend([Row::default(), heading("Commands")]);
    let commands = Command::ALL.iter();
    rows.extend(commands.map(|c| row(&format!("/{}", c.name()), c.description())));
    rows.extend([Row::default(), heading("Agents")]);
    rows.push(row("@name what to do", "Give a task to one of your agents"));
    rows
}

fn row(name: &str, about: &str) -> Row {
    let p = colors();
    Row::new(vec![
        Run::new(format!("  {name:NAMES$}"), ink(p.text)),
        Run::new(about, ink(p.muted)),
    ])
}
