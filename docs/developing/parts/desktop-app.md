# The desktop app

```text
src/
├── main.rs            starts the app, wakes the copy that is already running, or runs the service
├── app/               the application: owns the data and runs the actions
├── state/             what the app knows
├── views/             what you see, one module per part of the window
├── mascot/            Ferris: animation, 3D model, rendering
├── themes/            what a theme is, and where themes are kept
├── ui/                building blocks shared by the views and the mascot
└── platform/          everything that depends on the operating system
```

`app` knows about all of them. `views` use `state`, `themes`, `mascot` and `ui`. Nothing except `app` knows about
`views`, and `state` knows nothing about how things look.

## `app`

| File                | What it does                                                        |
| ------------------- | ------------------------------------------------------------------- |
| `mod.rs`            | `FerrisCodeApp`: creates everything                                 |
| `startup/`          | Window options; `graphics.rs` chooses the graphics card and asks it for no more than the app needs; `settings_file.rs` reads and writes `settings.toml`, and sets a file aside that it can't understand |
| `service/`          | What happens when the service connects, answers or is lost. `connection.rs` keeps the link to it, `notices.rs` decides when to announce an answer and where, `earlier.rs` asks for earlier messages and lets them go, `files.rs` keeps the files of the panel, only as long as their tab is open |
| `actions/`          | `handle` in `mod.rs` is the only place where an `Action` has an effect, with one line for each. What it calls is grouped: `messages/` has `typed.rs` for what was written in the text box, `sending.rs`, `choices.rs` for the model and the mode, `commands.rs` for what each `/` command of the app means, `side_chats.rs`, which starts and opens them, and `side_talks.rs`, which sends what is written in the panel, to a side chat or to an agent; `folders/` has `file_picker.rs`, which opens the system's windows for files, folders and saving a picture without blocking the app, `git_work.rs`, which remembers what was clicked in the Git tab until git is done, and `workspaces.rs`, which shows and removes folders; `screens/` has `opening.rs` for the pages, `panels.rs` for the side panels, `popups.rs` for the search and Settings, and `shortcuts.rs`, the global keyboard shortcuts |
| `window/`           | Show, hide to tray, quit, and resizing from the window's edges. `layout.rs` places the title bar, the side panels and the current view, `panels.rs` says how wide each side panel may be, so the center keeps its room; the details step aside while the preview is open, and everything does when the preview fills the window |
| `browsing/`         | The web page in the panel: starts it, puts it in its place, lets it rest and closes it; `glance/` lets the agent look at it; `stage.rs` does the same for the board of Ferris Studio, and saves what was changed by hand and where the pages lie |
| `appearance/`       | `wardrobe.rs` puts on the chosen look: colours, fonts, sizes, background and mascot. It adds and makes themes on a thread of its own, and looks whether the files of the theme changed, every second while the page is open and when you come back to the window; `mod.rs` is what a click in Settings does |

## `state`

`store/` holds what came from the service: `news.rs` takes in each event, `open_session.rs` is the session on the screen, `earlier.rs` what is known of its messages that are not here, `entered_plan.rs` notices that a sign-in just worked. The rest holds what belongs to
the window:

| File            | What it holds                                                       |
| --------------- | ------------------------------------------------------------------- |
| `mod.rs`        | `UiState`                                                           |
| `navigation.rs` | The page you are on, and where you can go back to                   |
| `action.rs`     | Everything a user can do                                            |
| `earlier.rs`    | Which earlier messages a view wants to read, and which it no longer needs |
| `composer/`     | The message being written: text, files, folder, branch, model, mode, thinking, effort; `drafts.rs` keeps what was written in each session, `greeting.rs` is the line at the top of the New session screen, another one each time, `reply.rs` the answer to a question of the agent, until it is sent |
| `composer/suggestions/` | The list that opens after `/` and `@`: `app_command.rs` has the commands of the app, `typed.rs` reads what is at the cursor, `entry.rs` finds what fits, `list.rs` remembers what is selected |
| `popups/`       | `dialog.rs` is the dialog that is open: trust, rename, delete, remove a workspace, undo, “you're using your plan” or “not implemented yet”; `notices/` has the answers to announce |
| `side_panels/`  | `panels.rs` has the side panels and their sizes; `preview/` the open tabs and, in `line_notes.rs`, what is being written next to a line of code, `git.rs` what is chosen in the Git tab, `site.rs` the site of a session: address, title, whether it loads; `address_of` turns what was typed into an address or a search; `talks/` what is being written to a side chat or an agent (`draft.rs`) and what is shown of a team (`team_view.rs`); `studio/` the board: `mod.rs` has its pages, `hearing.rs` takes in what the board says, `stage.rs` is what the two say to each other, `design/` is one page with its `history.rs` and `saving.rs`, `markup/` finds its parts in the file, `style.rs` changes a `style` |
| `appearance.rs` | The themes that were found, and what is wrong with a theme, a background or a mascot |
| `settings/`     | Settings and preferences; `mcp.rs` is the form for a server, `own_provider.rs` the one for a provider of the user, `saved.rs` is what is remembered between runs |

A card for a permission or a question takes the keyboard, so `ReplyState` ignores keys for a moment after it opens:
an Enter meant for a message must not become a yes.

## `views`

| Module                  | Part of the window                                             |
| ----------------------- | -------------------------------------------------------------- |
| `home/`                 | New session screen: `backdrop/` paints what is behind it and under the sidebar: the beach or the lights with a shader, or a picture; `tide.rs` says how fast the sea moves and when it rests, `ferris/` is the crab |
| `frame/`                | What is around every page: `titlebar/` has the navigation, the title of the session and the window buttons, `sidebar/` the list of sessions, `connection/` the connecting card and the “Service unavailable” notice |
| `session/conversation/` | The messages. `message/` draws one: `answer_text/` the Markdown, with a file each for lines, lists, tables and code, `tool_call.rs`, `task_list.rs`. `cards/` are the rows that open a plan, an agent or a web page in the preview, drawn by `reference.rs`, and `changed_files.rs`, which offers to undo changes. In `thread/`, `answers.rs` puts what belongs to one answer together, for the buttons under it. `offscreen.rs` keeps the place of a message that is far from the screen instead of drawing it, and `scrolling/` asks for the page before when you come near the top and lets go of what is far above when you go down. `nearby.rs` knows which messages are near the screen, and `place.rs` keeps what you read in its place when pages come and go or the column gets another width |
| `session/conversation/thinking/` | What the agent does right now: `status.rs` is the line next to Ferris and the menu it opens, `busy_words.rs` what is said there, `steps.rs` the thoughts and steps inside, `thought.rs` the row that stays after the answer |
| `session/composer/`     | The text box. `lists/` is what stands above it: the messages that wait (`waiting.rs`), `attachments.rs` and `suggestions.rs`. `footer/` is the row under the text: `workspace_menu.rs` (folder and branch), `mode_picker.rs`, `model_picker.rs`, `thinking.rs` (the bulb and the levels of effort); its `mod.rs` shares the room between them, so a long name never covers its neighbour |
| `session/requests/`     | The cards that take the place of the composer when the agent asks: `permission/`, `question.rs`, `plan.rs` |
| `workspaces/`           | The page with the folders you work in: `card.rs` is one of them, with its sessions, `head.rs` the row that is always seen, `menu.rs` what can be done with it |
| `side_panels/details/`  | Panel with the environment and the lists of agents, MCP servers, processes and changed files, each one in `lists/`; in `parts/`, `section.rs` is a list with a name that hides and shows it, `entry.rs` a row, `more.rs` the *Show more* under them; `lists/usage.rs` is the row with what is left for the chosen model |
| `side_panels/preview/`  | Panel with tabs: `code/` for changes, git and processes, `document/` for a plan or a file, one module for each kind (in `code/`, `plus.rs` is the **+** next to the lines and `line_note.rs` the box under them), `studio.rs` for the board, `site.rs` for a web page, `talks/` for who can be talked to: `agents/` all of them or one, `aside.rs` a side chat, `team/` what the agents wrote to each other, `input.rs` the box they share. In `top/`, `tabs.rs` switches between them and `header.rs` is the row above each |
| `popups/dialogs/`       | `permission/` has trust a folder and turn on full auto, which share the list in `abilities.rs`; `session/` has rename, delete, undo and removing a workspace; `information/` has `picture.rs`, which shows one large, to copy or save, `plan_in_use.rs`, which says once what a plan is used for, and `not_yet.rs`, which stands in for what isn't built |
| `popups/copy_menu.rs`   | What a right click on a text offers |
| `popups/notices/`       | “Answer ready” and “Needs your answer”: `card.rs` is one card, `window.rs` shows them over other programs |
| `popups/search/`        | Session search; `matching.rs` ranks the results                |
| `settings/`             | `app/` has the pages about the app itself and the search engine: `appearance/` has one file for each group of settings and the cards of the `themes/`, `about/new_version.rs` says that there is a new version; `providers/` (`list.rs` those with a key, `plans.rs` the subscriptions), `mcp/` and `prompts/` (skills and agents) those of what the agent uses, `usage/` what was used and what is left, one `card.rs` for each provider, `controls/` the switches and fields they share |
| `shared/`               | What more than one of them draws: in `agents/` how an agent or a letter between two looks; in `content/` plans, diffs and terminal text (`output/`), pictures, files and folders; in `menus/` `session_menu.rs`, the menu of a session, and `model_search.rs`, which finds a model in a long list |

Everything that opens over the page is a little transparent, from a small menu to Settings: `ui/surfaces/glass.rs` says how much for each. egui can't blur what is
behind a pane, so the page does its part: over the beach `Look::hush` makes it softer and darker as a dialog opens, and elsewhere the page fades
(`glass::behind`). That keeps the words on the pane easy to read. `glass::text_box` is the box you write in: see-through over the background of the home page, solid in a conversation.

Each view has a `show` function that takes a `ViewContext`: the store, the UI state, the time and
the list of actions.

## `ui`

| Module             | What it has                                                          |
| ------------------ | -------------------------------------------------------------------- |
| `theme/`           | The colours and fonts in use. `colors/palette.rs` has the name of each colour, `contrast.rs` makes words readable on what is behind them, `fade.rs` goes from one look to the next; `fonts/` finds the installed ones, with one file for each system |
| `widgets/controls/` | `buttons/`, with a file for each kind, inputs, menus; `scrolled_text.rs` keeps a long text in a box with a scrollbar, `keys.rs` says which keys send a message |
| `widgets/display/` | Text, shimmering placeholders, `fold.rs` for what opens and closes, `indicators.rs` for the signs of what works, waits or failed |
| `surfaces/`        | `drawer/`: side panels that slide and resize; `floating_card.rs`: the detached cards they are drawn on; `glass.rs`: the transparent panes of dialogs, menus, search and Settings |
| `motion/`          | Open and close timing; `frame_pacing.rs` says how often to redraw: `QUIET` is for what only moves in the background |
| `text/`            | `markdown/`, where `paths.rs` finds the names of files in an answer; `syntax/`, the colours of code; `selection/` lets you select and copy, see below |
| `icons/`, `images/` | The icons, drawn with a `Pen`; the pictures of a conversation, the pages of a PDF and the films of a theme, each made on another thread |

**What works has a dot.** `widgets::pulse` is the only sign for it: a small dot that grows brighter and fainter, once in 2.4 seconds. All of them breathe together, so several on the screen
don't pull the eyes apart, and none is drawn when it can't be seen. A tab has none, because the row under it says the same.

**Selecting text.** egui can select across labels, but not across a page that draws only what is on the screen. `selection/` adds what is missing: a text is drawn with `selection::label`, `words` or, for
many lines, `rows`. As long as something is selected, `is_held` says so and everything is drawn, seen or not, so nothing drops out of what is copied. A `zone`, such as the conversation or a
panel, keeps a selection inside it and moves the page when the mouse is pulled past its edge. `selection::offer` adds a line to the menu of a right click over the area it is given.

**The colours of code.** `syntax/coloring/` works on a thread of its own, `code colors`, so the window never waits for it. `lines` gives what is known so far: a short text is usually ready within the `PATIENCE` of 6 ms, and a
longer one is drawn plain first and coloured in one of the next frames. While an answer is being written, `painter.rs` goes on from the last whole line instead of reading the text again. The patterns of the languages
are the heaviest thing in the app, up to 170 MB for ten languages, so each is prepared when it is first needed, and after a minute without new code (`REST_AFTER`) all of them are let go. What was already coloured stays in
`cache.rs`. `languages.rs` finds the language by its name, by the end of a file name or by a first line.

## `themes`

| Module     | What it does                                                                                                    |
| ---------- | --------------------------------------------------------------------------------------------------------------- |
| `format/`  | Reads the folder of a theme, one file for each part of its `theme.toml`. In `files/`, `mod.rs` finds the pictures and fonts that are named, only inside the folder, and `slots.rs` those that only lie in the right place; `naming.rs` makes a name from that of a file |
| `library/` | `built_in.rs` has the themes that come with the app, `shelf.rs` looks for those in the folder of the user, `adding.rs` copies one there; `starter/` makes a new one: `chosen.rs` puts in it what was chosen in Settings, `page.rs` changes lines of a `theme.toml` and leaves the others as they are |
| `look/`    | What is shown in the end: the theme, and over it what was chosen in Settings (`choice.rs`)                        |

**One format for all of them.** The themes of the app are the same kind of folder, in `assets/themes/`, so what they can do, a theme of the user can do. To add one to the app, make its folder there and name it in `built_in.rs`.
[The guide](../../../assets/themes/guide.md) describes the format; *Make my own* puts it in the new folder as `README.md`.

**A place for everything.** A theme is a whole folder: `background/`, `mascot/` with a folder for each state, and `fonts/`. What lies there is used without being named, and what `theme.toml` names goes first. The names of
these places stand once, as `PART` and `SLOTS` next to what reads them, and `starter/` makes its empty folders from the same lists, so a new theme always fits its reader. A mascot chosen in Settings is read
by the same code (`mascot::chosen`), from a folder without the rest of the theme.

**Three colours are enough.** `colors.rs` places every other colour between the background and the text of the theme, where it stands between those of the usual look, then `contrast.rs` moves the ones for words until they can be read.
A colour that the theme names is left as it is.

**A film of a theme.** `ui/images/film/` plays a GIF or a WebP. `decoding.rs` reads it on another thread, two pictures ahead, at the size it has on the screen. A short film is kept whole, up to 16 MB; a longer one is read again each time,
so its length doesn't cost memory. What isn't seen stops, and is let go after five seconds. The card of a theme in Settings shows the same films, smaller, and plays them only under the mouse.

## `mascot`

Ferris is a 3D model with no model file: every frame is computed.

```text
MascotState  ──▶  Act  ──▶  Pose  ──▶  Scene  ──▶  pixels
 "working"      "hammer"   where the   list of     wgpu, plus
                           claws are   3D parts    2D effects
```

| Module           | What it does                                                               |
| ---------------- | -------------------------------------------------------------------------- |
| `animation/`     | `acts/` has four acts for each state; in `performance/`, `playbill.rs` picks the next one and `actor/` plays it; `pose/` describes a body position, and `blend.rs` smooths the change between two |
| `model/`         | Turns a `Pose` into parts: `scene/` (the body and the camera), `props/` (laptop, mug, wrench…), `shapes/` (meshes and materials) |
| `render/`        | Draws the parts with `shader.wgsl`; `gpu/` keeps what the graphics card needs, `effects/` paints sparks, notes and confetti |
| `widget/`        | The egui widget the views use; `state.rs` is what Ferris is doing: idle, thinking, working, offline, announcing… |
| `motion/`        | `math.rs`, and `pathfinding.rs`: the way around obstacles when he walks home |
| `own/`           | The mascot of a theme or of the user. `stage.rs` plays its films where the widget would draw Ferris, and picks the nearest one for what it has no film of |
| `desktop_pet/`   | Ferris on the desktop, while the window is hidden in the tray. In `pet/`, `walking.rs` moves him, `pointer.rs` is about the mouse and `news.rs` about what he has to tell; `bubble.rs` is what he says |

## `platform`

| Module      | What it does                                                                |
| ----------- | --------------------------------------------------------------------------- |
| `screen/`   | Windows and monitors: `mod.rs` is the interface the rest of the app calls; `overlay.rs` is the window Ferris walks in |
| `desktop/`  | `tray/`, `app_icon.rs`, `file_dialog/`, which asks for a file or a folder, and `file_manager/`, which shows a file in its folder or opens it in its program. `wording/` has the sentences that are not the same everywhere |
| `process/`  | `service_process/` starts and stops the service, `single_instance.rs` finds the copy that is already running |
| `pdf/`      | Opens a PDF and draws its pages, with the engine of Windows or with Poppler |
| `web/`      | The web page in the panel                                                   |

Each of them has files of its own for Windows and for Linux; [Windows and Linux](../systems.md) says how they are kept apart. Only `screen/windows/`, `pdf/linux/`,
`web/edge/` and `web/webkit/helper/` have `unsafe` code.

**The web page in the panel.** `web/` is a browser that other parts of the app can use without knowing which one it is: `Browser` starts, goes to an address,
shows itself in a `Place`, and tells its `News`. On Windows it is `web/edge/`, with WebView2, the engine of Microsoft Edge: `engine.rs` starts and tunes it,
`page/events.rs` listens to it and refuses what a site may not do, `page/glimpse.rs` takes a picture of it, `pane.rs` is the small window it is drawn in. On Linux it is `web/webkit/`, with the same names inside
`helper/`, which runs in [a process of its own](../systems.md#how-it-works-on-linux). What both run in a page is in `web/scripts/`. On other systems `web/missing.rs` answers that there is none.

The page is drawn by the engine, not by egui. The view only keeps a place for it, an `egui::EmbeddedView` that the page lies above. After each frame egui says where that place is
and what the app painted over it, so `place_page` in `app/browsing/mod.rs` moves the window there and cuts out the menus and hints; when something covers it all, such as Settings, the page is hidden.

A site has one engine at most, started when it is first seen, and so has the board of Ferris Studio. Out of sight, whatever the reason, it goes through `STAGES`: less memory, standing still, closed. A page that is heard
stays awake. The `Site` of the session remembers the address, so a closed page loads again when it is back on the screen. To add another system, write a `Browser` next to `edge/` and `webkit/`.

**The board of Ferris Studio.** It is drawn in a second `Browser`, which gets `Content::Stage` instead of an address. The page it loads is ours: `stage/mod.rs` joins the files of `web/stage/` into one, `HOST`.

| In `web/stage/` | What it does                                                                                             |
| --------------- | -------------------------------------------------------------------------------------------------------- |
| `board/`        | `view.js` has the zoom and the place of the board, `pages.js` the pages on it, `frames.js` shows and runs one |
| `parts/`        | `finding.js` says what is under the mouse, `marks.js` draws the frame and the handles, `changes.js` puts on a new style and tells the app, `writing.js` lets you write in a text |
| `moving/`       | What a drag does: `carrying.js` moves a page or a part, `sorting.js` puts a part between the others, `sizing.js` makes it larger, `snapping.js` finds what to line up with, `steady.js` keeps the others in their place |
| `tools/`        | `bar.js` and `dock.js` are the tools and the side they stand on, `pill.js` the small bar above a part, `menu.js` the menu of a right click, `colours.js` the colours |
| `input/`        | `hands.js` turns the mouse into one of those jobs, with `wheel.js` and `keys.js`                          |
| `wire.js`       | Talks with the app: orders come in (`Order`), news go out (`Said`)                                       |

**What was moved by hand is a `style`.** A part that was dragged gets a `translate`, one that was made larger a `width`, a `height` or a `font-size`. So the page stays a page: the agent can read it, and it still fits a phone. With auto-adjust off,
`steady.js` notes where the others are before each change and holds them there after it, with a margin or a `translate` of their own. With it on, the part changes its place in the file instead (`Edit::Placed`).

Each page of the project is in a frame. On the board a frame runs no scripts and its animations stand at their end, so many pages cost little, and our page may look inside to see what was clicked. Every part has a number there
(`data-ferris`), given by `Markup::numbered`; the file never gets them. Only the page that is tried runs its scripts. It gets a frame that belongs to nobody, so they can't reach the board, and `stage/guest.js` tells the board which link was clicked.

The file is what counts: `Design` changes its text, tells the board to show the same change, and sends `SavePage` a moment later. The service writes it only when the file is still the one that was seen, so what the agent wrote
meanwhile is never lost.

The engine of the board has its own folder and no network: `FOR_THE_STAGE` in `edge/engine.rs` sends every connection to a proxy that isn't there, `helper/page/stage/` does the same on Linux, and the policy in `board.html` refuses it before that. The policy alone isn't enough: the
engine opens connections ahead of time, and WebRTC goes around it.

**A PDF.** `ui/images/pdf.rs` has one thread for each open document. The view asks for the pages it shows, as wide as they are on the screen, and the thread draws the newest wishes first; what isn't seen for a while is dropped.

---

[All pages](../../README.md)
