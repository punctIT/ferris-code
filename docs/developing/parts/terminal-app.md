# The terminal app

`crates/ferris-code-cui` shows in a terminal what the window shows on the desktop. It is made with
[AppCUI](https://github.com/gdt050579/AppCUI-rs), and talks to the same service.

```text
src/
├── main.rs            starts the app, or runs the service
├── app/               the window: menus, keys, panels, and the link to the service
├── desk/              what the app knows and what it can do
├── stage/             the middle: conversation, text box, questions, and the page of a new session
├── panels/            the lists on the left and on the right
├── dialogs/           everything that opens above the rest
├── ferris/            Ferris, his scenes and his beach
├── pixels/            a small canvas with two square pixels in each cell
├── text/              rows of coloured text, how wide they are, where they break, Markdown, and text one can edit
├── look/              colours, from the same theme as the window
├── platform/          everything that depends on the operating system
└── samples/           data for the tests
```

What both apps need is in [`common/src/client/`](common.md#what-the-two-apps-share): the link to the service, what is known of each session, the
words for a state, Markdown and the colours of code. Nothing of it is written twice.

## How a change goes through it

1. A key or a press becomes an `Action`, the same way for a menu, a command with `/`, a panel and a dialog.
2. `Desk::act` carries it out: it changes what the app knows, or sends a request to the service. If it needs an answer from the user, it returns a
   `Dialog`.
3. `follow` in `app/window.rs` then opens that dialog and has everything drawn again.

What the service says takes the same way back. `app/link.rs` waits for it on a thread of its own and wakes the window at most thirty times a
second, however fast the words come.

`Shared` is the one place where the `Desk` lives. A dialog runs a loop of its own inside AppCUI, and the window goes on behind it. So never
hold `read()` or `write()` while a dialog opens.

## The folders

| Folder                | What it has                                                                                   |
| --------------------- | --------------------------------------------------------------------------------------------- |
| `app/`                | `window.rs` is the window and what it does with each event, `bars.rs` the menus and the function keys, `rooms.rs` how the width is shared, `edge.rs` the edge one can drag, `motion.rs` how often the screen is drawn |
| `desk/`               | `action.rs` and `command.rs` list what can be done, `marks.rs` remembers what changed, `saved/` is `terminal.toml`; `work/` carries out the actions |
| `stage/`              | `parts.rs` shares the middle of the window between the folders below, `strips.rs` has the rows between them, `at_work.rs` the row with Ferris while an agent works |
| `stage/conversation/` | `cells.rs` keeps each piece of an answer as finished rows and makes again only the one that changed, `rows/` turns a piece into rows, `selection.rs` is for copying |
| `stage/composer/`     | The text box: `history.rs` has earlier messages, `suggestions.rs` the list after `/` and `@`  |
| `stage/card/`         | A question of the agent and its answers                                                       |
| `stage/home/`         | The page of a new session: the beach, a greeting, the folder and the text box                 |
| `panels/`             | `listing.rs` is a list one can walk through, `scrolled.rs` the control around it, `sessions.rs` and `details/` what stands in it |
| `dialogs/`            | `choosing.rs`, `naming.rs`, `asking.rs`, `provider.rs` and `reading.rs` are the kinds of dialog; `typing.rs` is their line to write on, `pages/` what `reading.rs` shows |
| `text/buffer/`        | Text one can edit, with its cursor and its keys. The text box, the answers to a question and the dialogs all use it |
| `ferris/`             | `mood.rs` says how he feels, `acts/` has three or four small scenes for each mood, `body/` draws him in a pose, `beach/` what is behind him, `tiny.rs` the tiny Ferris of a session, `corner.rs` his place under the details |
| `pixels/`             | `cells.rs` puts the canvas on the screen, `shades.rs` mixes colours and has the waves that scenes move with |
| `platform/`           | The clipboard, links, the bell, the keys and the kind of terminal, with [a file for each system](../systems.md) |

## Ferris

A cell of a terminal is twice as tall as it is wide. With `▀` and two colours it holds two square pixels, and that is all a `Canvas` does. So Ferris is a small
picture that is painted anew for each moment.

- **A pose** says where his claws, eyes, mouth and legs are: `Pose::default().face(Eyes::Glad, Mouth::Grin)`. `body/` draws it from a few lines of letters in
  `art.rs`, where each letter stands for a colour.
- **An act** is a function in `acts/`. It gets a `Show` with the canvas, the ground and the time, and draws one moment. `show.part()` goes up to 1 when the
  act begins and back to 0 when it ends, so that no act starts with a jump. To add one, write the function and name it in the list of its mood in `acts/mod.rs`; the acts of a mood take turns every ten seconds.
- **Nothing is kept between two moments.** The same time always gives the same picture, so tests can look at any of them, and `/motion` only has to
  stop the clock.
- **In a session he is tiny**: seven pixels wide and two high, so he fits in one row of text. `tiny.rs` has four pictures of him, one for each way to
  hold the claws, and says for each mood in which order they come. The poses and the acts are only for the beach.

`motion.rs` decides how often that happens: about eight times a second on the beach, four times in a session, and not at all when nothing changes. AppCUI writes the whole screen each time, so a faster pace costs more for every terminal.

## Code and chats

`Desk::kind` says which side is shown, as in the window. `set_kind` in `desk/work/opening.rs` goes to the other one and remembers the session that was open;
opening a session goes to its side by itself. What only code has is left out in a chat: `Desk::place()` has no folder there, `Fits` in `desk/command.rs`
says which commands remain, and `app/rooms.rs` gives no room to the details.

## Working with AppCUI

Its macros write most of a control: `#[MainWindow]`, `#[ModalWindow]`, `#[CustomControl]`, `#[derive(ListItem)]`, `menu!`, `key!` and `layout!`. A few things
aren't said in its book:

- `use appcui::prelude::*` brings a `common` of its own. Write `::common::…` in the files that use it.
- `emit = A` on a control called `Scene` makes a module called `scene`, so no file next to it can have that name.
- The control that was added last gets the keyboard first. The conversation is added last for that reason.
- A timer that was stopped never starts again. `keep_time` in `app/window.rs` pauses it instead.
- Behind a dialog AppCUI paints everything grey, pictures too. `Desk::is_behind_a_dialog` is there to leave them out.
- A dialog can't take events of its own controls that we made. A `Sheet` inside a dialog carries out its action itself, and `Enter` in a `Field`
  reaches the dialog as `on_accept`.

Two things go wrong in AppCUI 0.5.18 on Linux and macOS, and we go around them in one file each. When a newer version repairs them, both files
can become short again:

- **After the first change of size it sends the same news without end**, so no key gets through any more. `platform/terminal/unix.rs` listens for
  the change itself, tells AppCUI once, then makes it forget the size it keeps.
- **Letters such as `ș` or `é` come in pieces**, one byte or two at a time. `platform/keys/unix.rs` puts them together. That is also why the
  dialogs have a `Field` of ours and not the `TextField` of AppCUI. A few signs, such as `“`, `…` and `—`, are lost before we see them.

## Try it without a terminal

The tests run the whole app on a screen that AppCUI keeps in memory:

```rust
let trial = Trial::in_session("letters");
trial.runs(140, 30, "Keyboard.TypeText('hello') Keyboard.Press(Enter)");
assert!(format!("{:?}", trial.asked()).contains("hello"));
```

`Trial` has a session with everything in it, a service that only writes down what it was asked, and a folder that is gone afterwards. With
`Screen.Paint('name')` in the script, `cargo test -p ferris-code-cui -- --nocapture` prints the screen, colours included.

---

[All pages](../../README.md) · Next: [The installer](installer.md)
