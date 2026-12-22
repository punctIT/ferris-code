# Architecture

There are two programs. The **service** (`crates/service`) has the data and does the work. The **desktop
app** (`crates/rust-code-gui`) shows it. It is built with [egui](https://github.com/emilk/egui) through
`eframe`, drawn with `wgpu`, and has no data of its own.

## The idea in one minute

egui redraws the window from scratch every frame. So the app keeps its data in one place, the views
only read it, and every change goes through a single function.

```text
            ClientRequest                    ServerEvent
   app  ───────────────────▶  service  ───────────────────▶  state::store
    ▲                                                             │
    │ Action                                                      │ read
    └──────────────────────────  views  ◀─────────────────────────┘
```

1. The **service** sends `ServerEvent`s. `Store::apply` writes them into the `Store`.
2. The **views** read the `Store` and the `UiState` and draw the window.
3. A click pushes an `Action`. Views never talk to the service.
4. `RustCodeApp::handle` runs the actions after the frame: it changes the `UiState` or sends a
   `ClientRequest`.

`ClientRequest` and `ServerEvent` live in `crates/common/src/protocol.rs`.

## The connection

The two programs talk over a named pipe, `rust-code-service`, or a local socket on Linux and macOS.
`crates/common/src/pipe.rs` opens it, with the `interprocess` crate. `wire.rs`, next to it, has the format:
each message is one line of JSON.

1. Both sides send a `Greeting` with their `PROTOCOL` number. Raise it when a change to the messages would
   confuse an older copy. Anything that isn't a greeting is turned away.
2. The service sends `ServerEvent::Welcome`: all sessions, models and providers, and the default model.
3. After that, the app sends requests and the service sends events, in any order.

In the app, `connection.rs` keeps the link alive on its own thread: it tries again until the service
answers, and starts over when it is lost. `Store::link` says how it is going:

| `Link`         | What the user sees                                                             |
| -------------- | ------------------------------------------------------------------------------ |
| `Searching`    | The connecting card instead of the text box, shimmering lines in the sidebar; after a moment, “Service unavailable, retrying…” |
| `Online`       | The app                                                                        |
| `Lost`         | The last data, dimmed, and a “Service unavailable” notice; the draft is kept |
| `Incompatible` | The connecting card, asking to update rust-code                             |

After reconnecting, `app/service.rs` opens the current session again, or leaves it if it is gone.

Texts in the app never mention pipes, addresses or commands: those belong in this file and in the terminal.

While there is no connection Ferris is `MascotState::Offline`. Nothing in the protocol asks for it yet; when
the service can report that a model provider is unreachable, show the same state for that session.

## The service

| File        | What it does                                                                      |
| ----------- | --------------------------------------------------------------------------------- |
| `main.rs`   | Opens the pipe                                                                    |
| `server.rs` | One reader and one writer thread for each connected app                           |
| `git.rs`    | Reads the branches of a folder from its `.git` files, without running git         |
| `log.rs`    | The lines in the terminal. API keys never get there                               |
| `mock/`     | Sample data: `worker.rs` answers requests one by one, `world.rs` holds the sessions, `replies.rs` and `script.rs` write the fake answers, `sample_data/` has what you see at the start |

Several apps can be connected at once. An answer goes to the app that asked; changes go to all of them.

## Modules of the desktop app

```text
src/
├── main.rs            starts the app, or wakes the copy that is already running
├── app/               the application: owns the data and runs the actions
├── connection.rs      the link to the service
├── state/             what the app knows
├── views/             what you see, one module per part of the window
├── mascot/            Ferris: animation, 3D model, rendering
├── ui/                building blocks shared by the views and the mascot
└── platform/          everything that depends on the operating system
```

`app` knows about all of them. `views` use `state`, `mascot` and `ui`. Nothing except `app` knows about
`views`, and `connection` and `state` know nothing about how things look.

### `app`

| File           | What it does                                                        |
| -------------- | ------------------------------------------------------------------- |
| `launch.rs`    | Window options and graphics setup                                   |
| `mod.rs`       | `RustCodeApp`: creates everything                                    |
| `layout.rs`    | Places the title bar, the side panels and the current view          |
| `panels.rs`    | How wide each side panel may be, so the center keeps its room       |
| `actions.rs`   | `handle`: the only place where an `Action` has an effect            |
| `dialogs.rs`   | Opens the system's file and folder windows without blocking the app   |
| `service.rs`   | What happens when the service connects, answers or is lost          |
| `settings_file.rs` | Reads and writes `settings.toml`; a file it can't understand is set aside |
| `shortcuts.rs` | Global keyboard shortcuts                                           |
| `window.rs`    | Show, hide to tray, quit, and resizing from the window's edges      |

### `state`

`store.rs` holds what came from the service. The rest holds what belongs to the window: `mod.rs`
(`UiState`, navigation history), `composer.rs` (the message being written: text, files, folder,
branch, mode), `preview.rs` (open tabs), `panels.rs` (side panels and their
sizes), `settings.rs` (settings and preferences), `saved.rs`
(what is remembered between runs) and `action.rs` (the list of everything a user can
do).

### `views`

| Module          | Part of the window                                                     |
| --------------- | ---------------------------------------------------------------------- |
| `titlebar/`     | Navigation, preview tabs, window buttons                               |
| `sidebar.rs`    | List of sessions                                                       |
| `home/`         | New session screen: `backdrop.rs` and `beach.wgsl` paint the beach     |
|                 | (it runs under the sidebar), `ferris.rs` is the crab                   |
| `conversation/` | Messages, tool calls, task lists                                       |
| `composer/`     | The text box and its menus: `attachments.rs`, `workspace_menu.rs`      |
|                 | (folder and branch), `mode_picker.rs`, `model_picker.rs`               |
| `connection.rs` | The connecting card and the “Service unavailable” notice                     |
| `details.rs`    | Panel with the environment, changed files and processes                |
| `preview/`      | Panel with changes, a file or a process                                |
| `search/`       | Session search; `matching.rs` ranks the results                        |
| `settings/`     | One file per page; `providers/` has its own list and detail screens    |
| `output.rs`     | Diffs and terminal text, used by `conversation` and `preview`          |

Each view has a `show` function that takes a `ViewContext`: the store, the UI state, the time and
the list of actions.

### `ui`

`theme/` (colours for the dark and light themes, fonts), `icons.rs`, `widgets/` (buttons, inputs, menus, shimmering placeholders), `text/` (inline Markdown,
syntax highlighting), `drawer.rs` (side panels that slide and resize), `motion.rs` (open and close timing) and
`frame_pacing.rs` (how often to redraw).

### `mascot`

Ferris is a 3D model with no model file: every frame is computed.

```text
MascotState  ──▶  Act  ──▶  Pose  ──▶  Scene  ──▶  pixels
 "working"      "hammer"   where the   list of     wgpu, plus
                           claws are   3D parts    2D effects
```

| Module           | What it does                                                               |
| ---------------- | -------------------------------------------------------------------------- |
| `state.rs`       | What Ferris is doing: idle, thinking, working, offline…                    |
| `animation/`     | `acts/` has four acts for each state; `playbill.rs` picks the next one, `actor.rs` plays it, `blend.rs` smooths the change, `pose.rs` describes a body position |
| `model/`         | Turns a `Pose` into parts: `rig.rs` (body), `props/` (laptop, mug, wrench…), `mesh.rs`, `material.rs`, `camera.rs` |
| `render/`        | Draws the parts with `shader.wgsl`; `effects/` paints sparks, notes and confetti |
| `widget.rs`      | The egui widget the views use                                              |
| `pathfinding.rs` | The way around obstacles when he walks home                                |
| `desktop_pet/`   | Ferris on the desktop, while the window is hidden in the tray              |

### `platform`

`mod.rs` is the interface the rest of the app calls. `windows.rs` implements it and is the only file
with `unsafe` code; `unsupported.rs` is the fallback for other systems. `tray.rs`,
`single_instance.rs`, `overlay.rs` and `app_icon.rs` do what their names say.

## How to…

**Add something the user can do.** Add a variant to `Action` in `state/action.rs`, run it in
`app/actions.rs`, and push it from a view with `cx.act(...)`.

**Add a settings page.** Add it to `SettingsPage` in `state/settings.rs`, write
`views/settings/<page>.rs` with a `show` function, and connect it in `views/settings/mod.rs`.

**Add or change a colour.** Edit the table in `ui/theme/palette.rs`: each row has a name, the dark value
and the light value. Views read it with `color::<name>()`, which also follows the fade between themes.
The beach has its own table at the top of `beach.wgsl`.

**Add a menu.** Draw a button, pass its `Response` to `widgets::dropdown`, and fill it with
`widgets::MenuRow`s.

**Replace the sample data.** Write a module next to `mock/` in the service with the same `run` function: it
gets `Input`s and answers through the `Sender` of each app. Start it in `server::serve`. The app doesn't
change.

**Remember another setting.** If it is in `Prefs`, it is already saved. Otherwise add it to `Saved` in
`state/saved.rs`, in both `of` and `restore`.

**Add an animation.** Write a function in the right file under `mascot/animation/acts/`, then add the
act to `Act`, `length`, `at` and `for_state` in `acts/mod.rs`. Each state has exactly `PER_STATE` acts.

**Add an object for Ferris to hold.** Add it to `PropKind` in `mascot/animation/pose.rs`, build it in
`mascot/model/props/catalog.rs`, and connect it in `props/mod.rs`.

**Support another system.** Write a file next to `platform/windows.rs` with the same functions, and
select it in `platform/mod.rs`.

## Conventions

- The code has no comments. Names should say what a thing does; what they can't say goes in this file.
- `mod.rs` holds the entry point of a module. Helpers go in files next to it.
- Items are private by default, `pub(super)` when a neighbour needs them.
- Imports come in four groups: `std`, external crates, `common`, `crate`.
- Tests sit at the end of the file they test.
