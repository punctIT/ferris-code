# Architecture

There are three parts. The **agent** (`crates/agent`) talks to the models. The **service** (`crates/service`)
keeps the sessions, the providers and the keys, and runs the agent. The **desktop app**
(`crates/ferris-code-gui`) shows it all. It is built with [egui](https://github.com/emilk/egui) through
`eframe`, drawn with `wgpu`, and has no data of its own.

This page is about how they work together. Each one has a page of its own, with what is in every folder:

- [The service](parts/service.md)
- [The agent](parts/agent.md)
- [The desktop app](parts/desktop-app.md)

The commands of the agent run through [the sandbox](parts/sandbox.md) (`crates/sandbox`), so they reach only the project.
What the app and the service both know, and how they talk, is in [the shared types](parts/common.md) (`crates/common`).

One more, [the installer](parts/installer.md) (`crates/installer`), makes the files that others download. The app knows nothing about it.

To build it and to find where a change goes, see [Development](development.md). What differs from one system to another is in
[Windows and Linux](systems.md).

## The idea in one minute

egui redraws the window from scratch every frame. So the app keeps its data in one place, the views
only read it, and every change goes through a single function.

```text
            ClientRequest                    ServerEvent
   app  ───────────────────▶  service  ───────────────────▶  Store
    ▲                                                             │
    │ Action                                                      │ read
    └──────────────────────────  views  ◀─────────────────────────┘
```

1. The **service** sends `ServerEvent`s. `Store::apply` writes them into the `Store`.
2. The **views** read the `Store` and the `UiState` and draw the window.
3. A click pushes an `Action`. Views never talk to the service.
4. `FerrisCodeApp::handle` runs the actions after the frame: it changes the `UiState` or sends a
   `ClientRequest`.

`ClientRequest` and `ServerEvent` live in `crates/common/src/connection/protocol.rs`.

[The shared types](parts/common.md) says what else is there.

## The connection

The two programs talk over a named pipe, `ferris-code-service`.
`crates/common/src/connection/pipe/` opens it, with the `interprocess` crate. `wire.rs`, next to it, has the format:
each message is one line of JSON.

1. Both sides send a `Greeting` with their `PROTOCOL` number. Raise it when a change to the messages would
   confuse an older copy. Anything that isn't a greeting is turned away.
2. The service sends `ServerEvent::Welcome`: all sessions, models and providers, and the default model.
3. After that, the app sends requests and the service sends events, in any order.

In both apps, `client/connection.rs` in `common` keeps the link alive on its own thread: it tries again until the service
answers, and starts over when it is lost. `Store::link` says how it is going:

| `Link`         | What the user sees                                                             |
| -------------- | ------------------------------------------------------------------------------ |
| `Searching`    | The connecting card instead of the text box, shimmering lines in the sidebar; after a moment, “Service unavailable, retrying…” |
| `Online`       | The app                                                                        |
| `Lost`         | The last data, dimmed, and a “Service unavailable” notice; the draft is kept |
| `Incompatible` | The connecting card, asking to update ferris-code                             |

After reconnecting, `app/service/mod.rs` opens the current session again, or leaves it if it is gone.

Texts in the app never mention pipes, addresses or commands: those belong in this file and in the terminal.

While there is no connection Ferris is `MascotState::Offline`. `Activity::Offline` shows the same Ferris inside
a session, when the service is fine but the model can't be reached.

## One program to start, one to stop

The app starts the service: the same executable, with the argument `--service`. That way the two always
speak the same protocol. `service_process/` in [`common/src/client/`](parts/common.md#what-the-two-apps-share) does it, when `connection.rs` finds nobody at the
other end of the pipe, and again if the service stops by accident.

Everything must stop with the app, even when the app crashes. There are two ways out, and each is enough:

1. The service's standard input is a pipe held by the app. When the app goes away the pipe closes, and the
   service saves what it was doing and leaves. This works on every system.
2. On Windows the service is in a **job object** that the app holds. When the last handle to the job is
   gone, Windows ends every process in it, and whatever those processes started. On Linux the service leads a session of its own;
   the app looks for its members and ends them.

`on_exit` closes the pipe, waits up to 1.5 seconds, then closes the job or the session. Agents are tasks inside the service,
not processes, so they need nothing more. Each command they run gets a job of its own inside this one, on Linux a process group, so it can
be stopped with everything it started.

Each one is started by the one above, so Task Manager can show them as one entry, `ferris-code`, with the service and the
commands inside it. The name and the icon there come from `crates/common/windows/program.rc`, which the `build.rs` of each app
puts in the executable.

Hiding the window in the tray stops nothing.

For development, `cargo run -p service` starts the service alone, with its log in the terminal; the app uses
it if it is already there. With `FERRIS_CODE_PIPE` set to another name, both use that pipe, and the app starts
nothing by itself. Such an app also opens next to one that is already running.

## When an answer is ready

`Store::apply` returns `Applied::AnswerReady` when a session becomes `Done`, and `Applied::AnswerNeeded` when the
agent asks for something; `News` in `state/popups/notices/` names the two. Unless the user is looking at that
session, `app/service/notices.rs` puts it in `state/popups/notices/`, which knows which notices are up, how long each one has
left and how far it has come in; it holds one for each session and at most three. `Done` lasts only a moment, so a
notice stays until its time is up, unless the session gets busy again, is deleted or is opened. On every frame the
app says where they belong:

| `Place`  | When                                             | Who shows them                                  |
| -------- | ------------------------------------------------ | ----------------------------------------------- |
| `Inside` | The window is in front                           | `views/popups/notices/mod.rs`, above the error message |
| `Window` | Another program is in front, or it is minimized  | `views/popups/notices/window.rs`, a window of its own that never takes the focus |
| `Pet`    | It is in the tray and Ferris is on the desktop   | `mascot/desktop_pet/`, one at a time, in a speech bubble |

The notices are shared (`SharedNotices`) because the last two draw on their own, while the main window sleeps. A
click ends in `Notices::open`; the app picks it up on its next frame and shows that session.

Ferris on the desktop lets clicks through to the programs below until the mouse moves onto him. A click counts as
his only if the system says his window is the one on top at that point (`Overlay::is_on_top_at`); otherwise clicks
meant for other programs would open the app. For the same reason one click only makes him celebrate: it takes a double
click to open the window. A click on his speech bubble opens the session it talks about.

Besides him, the window is brought to the front by the tray, by a notice and by a second start of the program.
The second one asks through a pipe (`platform/process/single_instance.rs`) and has to send `SHOW`; other programs that only look
at the pipes of the computer don't open anything.

A minimized window doesn't run `App::ui`, so `app/service/notices.rs` asks for one frame with `RequestPaintWhileHidden` to open
the second window. Wake the app from another thread with `request_repaint_of(ViewportId::ROOT)`: the plain
`request_repaint` may wake one of the small windows instead.

## Staying light

The window is redrawn only when something asks for it. Animations ask through `ui/motion/frame_pacing.rs`, never with
`request_repaint` in a loop, and `app/window/mod.rs` sets a ceiling for all of them:

| The window is…                                   | At most              |
| ------------------------------------------------ | -------------------- |
| In front                                         | What each view asks: `LIVELY` (60), `CALM` (30) or `QUIET` (15) |
| Visible behind another program                   | 30 frames a second   |
| Fully covered, or on another virtual desktop     | 2 frames a second    |
| Minimized or in the tray                         | It isn't drawn       |

- The beach is drawn and blurred at half size, 30 times a second at most (`Scene::looks_like`), into a texture.
  Frames in between only copy it.
- `wgpu` reserves memory in small blocks (`MemoryHints::MemoryUsage`) and prefers the power-saving graphics card.
  `WGPU_POWER_PREF=high` picks the other one.
- What the service says while agents work, such as every word they write, is drawn together, 30 times a second at most (`Update::is_seen_within` in `connection.rs`). Answers to
  a click are drawn at once.
- Ferris on the desktop moves 30 times a second, and 60 only while he is dragged, falls, celebrates or has news.
- The service has no timers of its own: it sleeps until an app, a model or a due moment wakes it.

---

[All pages](../README.md) · Next: [The shared types](parts/common.md)
