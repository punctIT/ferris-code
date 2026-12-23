# Architecture

There are three parts. The **agent** (`crates/agent`) talks to the models. The **service** (`crates/service`)
keeps the sessions, the providers and the keys, and runs the agent. The **desktop app**
(`crates/rust-code-gui`) shows it all. It is built with [egui](https://github.com/emilk/egui) through
`eframe`, drawn with `wgpu`, and has no data of its own.

To build it and to find where a change goes, see [Development](development.md).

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

`ClientRequest` and `ServerEvent` live in `crates/common/src/connection/protocol.rs`.

Everything both sides know is in `crates/common`: `connection/` (the pipe and the protocol), `sessions/`,
`providers/`, `project/`, and `data.rs`, which says where the app keeps its files. The types are used by their name
alone, `common::Message`, whatever folder they are in.

## The connection

The two programs talk over a named pipe, `rust-code-service`, or a local socket on Linux and macOS.
`crates/common/src/connection/pipe.rs` opens it, with the `interprocess` crate. `wire.rs`, next to it, has the format:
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

While there is no connection Ferris is `MascotState::Offline`. `Activity::Offline` shows the same Ferris inside
a session, when the service is fine but the model can't be reached.

## One program to start, one to stop

The app starts the service: the same executable, with the argument `--service`. That way the two always
speak the same protocol. `platform/service_process.rs` does it, when `connection.rs` finds nobody at the
other end of the pipe, and again if the service stops by accident.

Everything must stop with the app, even when the app crashes. There are two ways out, and each is enough:

1. The service's standard input is a pipe held by the app. When the app goes away the pipe closes, and the
   service saves what it was doing and leaves. This works on every system.
2. On Windows the service is in a **job object** that the app holds. When the last handle to the job is
   gone, Windows ends every process in it, and whatever those processes started.

`on_exit` closes the pipe, waits up to 1.5 seconds, then closes the job. Agents are tasks inside the service,
not processes, so they need nothing more. Each command they run gets a job of its own inside this one, so it can
be stopped with everything it started. On other systems a command gets its own process group.

Each one is started by the one above, so Task Manager can show them as one entry, `rust-code`, with the service and the
commands inside it. The name and the icon there come from `windows/app.rc`, which `build.rs` puts in the
executable.

Hiding the window in the tray stops nothing.

For development, `cargo run -p service` starts the service alone, with its log in the terminal; the app uses
it if it is already there. With `RUST_CODE_PIPE` set to another name, both use that pipe, and the app starts
nothing by itself. Such an app also opens next to one that is already running.

## When an answer is ready

`Store::apply` returns `Applied::AnswerReady` when a session becomes `Done`, and `Applied::AnswerNeeded` when the
agent asks for something; `News` in `state/notices.rs` names the two. Unless the user is looking at that
session, `app/notices.rs` puts it in `state/notices.rs`, which knows which notices are up, how long each one has
left and how far it has come in; it holds one for each session and at most three. `Done` lasts only a moment, so a
notice stays until its time is up, unless the session gets busy again, is deleted or is opened. On every frame the
app says where they belong:

| `Place`  | When                                             | Who shows them                                  |
| -------- | ------------------------------------------------ | ----------------------------------------------- |
| `Inside` | The window is in front                           | `views/notices/mod.rs`, above the error message |
| `Window` | Another program is in front, or it is minimized  | `views/notices/window.rs`, a window of its own that never takes the focus |
| `Pet`    | It is in the tray and Ferris is on the desktop   | `mascot/desktop_pet/`, one at a time, in a speech bubble |

The notices are shared (`SharedNotices`) because the last two draw on their own, while the main window sleeps. A
click ends in `Notices::open`; the app picks it up on its next frame and shows that session.

Ferris on the desktop lets clicks through to the programs below until the mouse moves onto him. A click counts as
his only if Windows says his window is the one on top at that point (`Overlay::is_on_top_at`); otherwise clicks
meant for other programs would open the app. For the same reason one click only makes him celebrate: it takes a double
click to open the window. A click on his speech bubble opens the session it talks about.

Besides him, the window is brought to the front by the tray, by a notice and by a second start of the program.
The second one asks through a pipe (`platform/single_instance.rs`) and has to send `SHOW`; other programs that only look
at the pipes of the computer don't open anything.

A minimized window doesn't run `App::ui`, so `shell` asks for one frame with `RequestPaintWhileHidden` to open
the second window. Wake the app from another thread with `request_repaint_of(ViewportId::ROOT)`: the plain
`request_repaint` may wake one of the small windows instead.

## Staying light

The window is redrawn only when something asks for it. Animations ask through `ui/frame_pacing.rs`, never with
`request_repaint` in a loop, and `app/window.rs` sets a ceiling for all of them:

| The window is…                                   | At most              |
| ------------------------------------------------ | -------------------- |
| In front                                         | What each view asks: `LIVELY` (60) or `CALM` (30) |
| Visible behind another program                   | 30 frames a second   |
| Fully covered, or on another virtual desktop     | 2 frames a second    |
| Minimized or in the tray                         | It isn't drawn       |

- The beach is drawn and blurred at half size, 30 times a second at most (`Scene::looks_like`), into a texture.
  Frames in between only copy it.
- `wgpu` reserves memory in small blocks (`MemoryHints::MemoryUsage`) and prefers the power-saving graphics card.
  `WGPU_POWER_PREF=high` picks the other one.
- Ferris on the desktop moves 30 times a second, and 60 only while he is dragged, falls, celebrates or has news.
- The service has no timers of its own: it sleeps until an app, a model or a due moment wakes it.

## The service

```text
crates/service/src/
├── lib.rs          `run`: opens the pipe and starts the threads; `Owner` says if an app is waiting on it
├── server.rs       one reader and one writer thread for each connected app; turns requests into `Input`s
├── log.rs          the lines in the log; messages and API keys never get there
├── sessions/       the sessions, explained below
├── providers/      which providers there are, how they are and what they used
├── mcp/            the MCP servers of the user and of the projects
├── consent/        what the user agreed to
├── project/        what can be read from the user's folder
└── storage/        how things are kept on this computer
```

| File                     | What it does                                                                 |
| ------------------------ | ---------------------------------------------------------------------------- |
| `providers/mod.rs`       | Checks the providers and chooses the model                                   |
| `providers/provider.rs`  | One provider                                                                 |
| `providers/catalog.rs`   | The providers we know                                                        |
| `providers/address.rs`   | Completes the address of a server in your network                            |
| `providers/saved.rs`     | What is in `providers.toml`                                                  |
| `providers/usage.rs`     | What was used in the last 7 days and the newest limits, in `usage.toml`      |
| `consent/folders.rs`     | Which folders the user trusts, in `trusted.toml`                             |
| `consent/per_folder.rs`  | What is always allowed in each folder: commands, sites, MCP servers and their tools, in a file for each |
| `mcp/mod.rs`             | Keeps the running servers of each folder and stops those nobody uses         |
| `mcp/own.rs`             | The servers the user added, in `mcp-servers.toml`, and their secrets         |
| `mcp/draft.rs`           | Turns what was written in Settings into a server, or says what is wrong      |
| `mcp/choices.rs`         | Which servers are on, and which of a project may start                       |
| `mcp/shown.rs`           | What the apps see of a server                                                |
| `project/files.rs`       | Reads a file for the preview, never outside the folder of the session        |
| `project/branches.rs`    | Reads the branches of a folder from its `.git` files, without running git    |
| `storage/keys.rs`        | API keys, in the credential store of the system                              |
| `storage/saved_file.rs`  | Reads and writes a TOML file; one it can't understand is set aside           |

Several apps can be connected at once. An answer goes to the app that asked; changes go to all of them.

**One thread owns the state.** `sessions/hub/` gets `News`: a request from an app, progress from a running agent, or
the result of a provider check. Agents run on a small `tokio` runtime and only send `News`, so nothing needs
a lock. Each run has a number; news from a run that was stopped is ignored. The hub is one `struct` with its
methods spread by subject:

| In `sessions/`      | What it does                                                                |
| ------------------- | --------------------------------------------------------------------------- |
| `session.rs`        | One session and its `Run`                                                   |
| `archive.rs`        | The files on disk                                                           |
| `wording.rs`        | Turns failures into sentences                                               |
| `hub/mod.rs`        | Waits for news and sends each piece where it belongs                        |
| `hub/requests.rs`   | Sends each request of an app to the method that answers it                  |
| `hub/publishing.rs` | Sends events to one app, to the others or to all                            |
| `hub/managing.rs`   | Open, create, rename, pin, delete                                           |
| `hub/lookups.rs`    | Reads a folder, a file or the skills and agents on another thread and answers the app |
| `hub/answering/`    | One answer: `mod.rs` starts it, `preparation.rs` gathers what the model needs, `work.rs` runs the agent, `progress.rs` writes down what it reports, `blocks.rs` changes a message, `asks.rs` handles questions, `helpers.rs` keeps the agents it sends, `waiting.rs` keeps what the user writes meanwhile, `ending.rs` closes it |
| `hub/changing.rs`   | Changes the mode while the agent works, stops a process, undoes changes     |
| `hub/spending.rs`   | Counts what an answer used, for the session and for the provider            |
| `hub/serving.rs`    | Adds, changes, switches and starts MCP servers                              |
| `hub/saving.rs`     | Writes a message down, and says so when that fails                          |

**Messages sent while the agent works.** A `SendPrompt` for a session that is busy goes in its line (`Session::waiting`), and
the apps get the whole line with `WaitingChanged`. Before each step the agent asks `Host::words` for the next message
(`turn/listen.rs`). The hub then closes the answer so far, adds the message to the conversation and starts a new answer
in the same run, so changes made after it are counted, and undone, with that message. What still waits when the answer ends
starts the next one. `SendWaiting` stops the run and answers that message first. After a stop or a failure the line stays as
it is. It isn't saved on disk.

**Trusted folders.** The app starts with no folder. When the user picks one, `ReadFolder` answers with a
`FolderAccess`: `Trusted` comes with its branches, `Untrusted` with nothing, because nothing in it is read
before the user agrees. The app then asks (`views/dialogs/trust.rs`) and sends `TrustFolder`. The service decides, not the
app: it refuses a `NewSession` in a folder that isn't trusted. Trust covers the folders inside, and paths are
compared after links and `..` are resolved. The list is kept with the app's data, never in the project, so a
downloaded project can't trust itself. Commands that are always allowed are kept the same way, for the same reason.

**Sessions on disk.** `sessions/<id>.jsonl` starts with a header and gets one line for each finished message,
together with what the model must be told about it. Lines are only added, so a crash costs at most the last
one, which is then skipped. Only a new title or a pin rewrites the file, through a copy that takes its place at the
end. Headers are read at start, messages when a session is opened.

**Helpers are sessions too.** An agent sent by another one gets a session of its own, with `parent` set to the one that sent it, so
its conversation streams, is saved and is opened like any other. The conversation of the lead holds a `Block::Agent` for it, the
card, which `helpers.rs` keeps in step with what the helper does. The apps get helpers in the list of sessions and leave them
out of what they show. What belongs to both is kept once, with the lead: a question of a helper shows up in both conversations
and can be answered in either, files it changes are undone from the lead, and what it used counts for both sessions but once for
the provider. Stopping the lead stops its helpers, stopping a helper lets the lead go on, and deleting the lead deletes them all.
Nobody writes to a helper, so the service refuses a prompt for one. In the app, `Store::open` is the conversation in the middle
and `Store::agent` the one of a helper next to it, in the preview panel; `open_the_shown_agent` asks for the second one whenever
its tab comes to the front. Both show it with `conversation::thread`.

**Usage.** The agent reports `Progress::Used` after each answer of a model and `Progress::Limits` when one starts. The
session keeps its own total in its file. `providers/usage.rs` keeps a total for each day and provider, and the newest limits of
each model. Providers refill their limits little by little, so `Limit::after` works out what is left now from what was
left then.

**Keys.** They go from the app to the service once, and from there into the credential store. The app only ever gets a
masked hint back. The variables and headers of an MCP server are kept the same way, and the app gets only their names.

**MCP servers.** `mcp/` decides which servers a folder has: those in its `.mcp.json`, if the folder is trusted, then those of the
user. A server of a project starts only after a yes for exactly that definition, kept as a fingerprint in
`allowed-servers.toml`, so a change to the file asks again. The servers of a folder run once, whatever number of sessions use them, and
stop after 30 minutes without an answer. When something changes, `News::ServersChanged` makes the hub send `McpServers` to all
apps. The app asks for the list with `ReadMcpServers` whenever the folder on the screen changes, and keeps one for each folder.

## The agent

| Module         | What it does                                                                    |
| -------------- | ------------------------------------------------------------------------------- |
| `turn/`        | `run`: one answer, from the question to the last word. `step/` does what the model asked for, one file for each kind of tool, `listen.rs` reads what the user wrote meanwhile, `patience.rs` waits and tries again, `summarize.rs` makes room in a long conversation, `guard.rs` stops a model that goes in circles |
| `provider/`    | The models, one module for each kind of API: `chat_completions/` for Ollama, Atomic Chat and everything that looks like them, `groq.rs` for what is different at Groq, `responses/` for OpenAI, `claude/` for Anthropic, through its SDK, and `gemini/` for Google. `http.rs` sends and listens, `events.rs` cuts a stream into events, `problem.rs` reads what a provider says when it refuses. `endpoint.rs` has addresses and keys, `limits.rs` reads the limits in the headers, `failure.rs` names what can go wrong |
| `tools/`       | What the model can do, one file for each tool. `kit.rs` holds what the tools of a session share, `role.rs` says who may use which, `allowed.rs` is the set of tools an agent gets |
| `subagent/`    | Agents sent by the main one: `own/` finds the ones the user wrote, `crew.rs` knows all of them and writes their instructions, `dispatch.rs` runs them, `report.rs` writes what the main agent reads |
| `files/`       | Changing files: `seen.rs` remembers what the model read, `text.rs` keeps line endings and encoding, `diff.rs` shows the difference, `journal.rs` can undo it |
| `commands/`    | Running commands: `shell.rs` picks the shell, `family.rs` holds everything a command started, `transcript.rs` keeps what it printed, `running.rs` is one command |
| `workspace/`   | `boundary.rs` decides what is inside the folder, `secrets.rs` which files may hold secrets |
| `mcp/`         | MCP servers: `definition/` reads `.mcp.json`, `line/` carries messages to a program or an address, `connection.rs` greets the server and asks for its tools, `tool/` makes them look like ours, `servers/` starts them, watches them and says how they are |
| `web/`         | Web pages: `address.rs` says what is an address and which site it belongs to, `network.rs` keeps public names out of private networks, `visit.rs` opens a page and follows it when it moved, `html/` turns it into text, `page.rs` splits that into lines, `shelf.rs` keeps the last pages of an answer |
| `permission/`  | The mode, what the user already agreed to, and what still needs a question        |
| `skills/`      | Finds skills, fills in their arguments, writes the list the model sees           |
| `rules/`       | Reads `AGENTS.md` and the other rule files                                       |
| `markdown/`    | What skills, agents and rules share: front matter, reading files from the project or from home (`shelf.rs`), the lists the model sees (`catalog.rs`), cutting a text that is too long |
| `context/`     | `instructions.rs` writes the first message, `budget.rs` says how much fits, `window.rs` leaves out what doesn't, `notes.rs` asks for a summary and reads it |
| `fake/`        | A small web server that plays the model in tests, and a pretended MCP server, behind the `fake-model` feature |

It knows nothing about windows, pipes or sessions: `turn::run` gets a `Task` and talks to a `Host`, which hears
the `Progress` and answers questions.

```text
          ┌──────────────── the model answers ────────────────┐
question ─┤                                                   ├─ no tools asked for ─▶ done
          └─ a result for each tool ◀─ step::take ◀─ tools ───┘
```

| When                         | What `turn::run` does                                                |
| ---------------------------- | -------------------------------------------------------------------- |
| Nobody answers               | Says `Offline` and keeps trying until it works or the user stops it   |
| The answer breaks off        | Starts it over, twice at most                                        |
| The minute's limit is used up | Says how long, waits, and goes on. Longer waits, like the daily limit, end the turn |
| The message is too large     | Sends half as much, three times at most                              |
| The conversation doesn't fit | Has the older part summarized first, then goes on                    |
| The key is rejected          | Ends the turn at once                                                |

The fixed part of a request always comes first and never changes, because providers don't count what they
have already seen. An API key is only sent over `https`, or to this computer.

**It can't run forever.** A turn ends after 50 steps, when the same call comes back a third time, or after four answers
in a row whose calls make no sense. The model hears what was wrong with a bad call, so it can correct itself.

**The boundary.** Every path from the model goes through `Boundary::locate`. It resolves links, `..` and different ways
to write the same path before it compares, also for files that don't exist yet. `Permissions` then says whether
the user has to agree. The answer comes back through `Host::ask`; a no reaches the model together with the reason.
Files that may hold secrets are asked for one by one, and `search` skips them and says so.

**Permissions.** `Permissions` gives a `Verdict`, and checks in this order:

1. Writing in `.git` is never allowed.
2. In plan mode nothing is changed or run. The tools that do it aren't even offered to the model; `propose_plan` is there
   instead.
3. Outside the folder, ask.
4. A file that may hold secrets, ask, even inside the folder and in every mode.
5. A tool of an MCP server: ask, unless the user always allows that tool here. In plan mode only those that say they just
   look are offered.
6. A command the user always allows, go on. Only exactly the same text counts, so allowing `npm test` doesn't allow
   `npm test && something else`.
7. Otherwise the mode decides: edits are asked for or accepted, commands are always asked for.

The mode is shared with the running turn, so a change counts from the next step.

**Plans.** `propose_plan` shows the plan and asks through `Host::ask`, like any other permission. In the app `Applied::PlanProposed`
opens it in the preview; a newer plan takes the tab of the one before. A yes carries the mode to
work in (`AskAbout::mode_after`), which the agent, the service and the app all take from the same place. The next step then
has the tools that change things. A no with words goes back to the model, which changes the plan; a no without words makes it
ask what should be different.

**Helpers.** `spawn_agent` sends an `Errand`. `Dispatch::send` asks the `Host` for a `Helper`, another `Host` with its own place
to report to, and runs a turn for it with a fresh conversation: only the brief and the task. Its last words are the result of
the call. Calls that come one after another run together, up to `Patience::agents_at_once`: one for each 30,000 tokens a minute
that the provider allows, four at most, and one when it doesn't say. Those that may change files wait for each other. A helper
has the same permissions and journal as its lead, but its own `Seen`, so it reads a file before it changes it. It can't send
agents, ask questions of its own or keep a list, and a turn sends 12 at most. An *explore* helper has only the tools that look,
and `Toolbox::read` refuses the others even if the model asks for them.

**Changing files.** `edit_file` needs a file that the model has read and that hasn't changed since; `Seen` compares
fingerprints, so work done meanwhile in an editor is never overwritten. `Change::prepare` works out the new text and the
difference for the card, and `apply` checks again before it writes. `Journal` first saves the file as it was. Undo puts
each file back as it was at a question of the user, and leaves alone every file that is no longer what the agent wrote.

**Running commands.** A command gets one pipe for everything it prints, and nothing to read. The model sees the end and
the beginning of a long output, with the middle left out. A command that takes too long is stopped; one that runs in the
background is a `Process`, which `check_command` can read, wait for or stop.

**What fits.** `Budget` takes the smaller of the context window and the limit per minute. Results of tools, rules and the
lists of skills and agents each get a share of it. When a conversation doesn't fit, `window.rs` first forgets old results of
tools, then leaves out the oldest questions together with everything that belongs to them, so a call never loses its
result.

**Summaries.** Before anything is left out, `Window::parting` splits the conversation: the older part, and what must stay as
it is, namely the current question and the last step. If the older part is worth a request, `summarize` has the model write
notes about it, and `Window::replace` puts them in its place as `ChatMessage::Summary`. When that fails, the turn goes on
with what fits, and doesn't try again. The session file keeps every message; when it is opened, the model gets only what
comes from the last summary on. `/compact` runs the same thing, with `turn::compact`, without a question.

**Thinking.** The list of models says for each one if it thinks: `Never`, `Optional` (it can be turned off), `Reducible` (it
always thinks, but can be asked to think less) or `Always`. The app sends what the user wants with every message
(`HowToAnswer`), and `providers/mod.rs` turns it into `Question::thought`: `Usual`, `Brief`, `Off`, or nothing, and then the
model does what it does by itself. Each API is told in its own way, in its own module. Only Claude and Gemini say which models
can think; for the others it is worked out from the name, in `groq.rs`, `responses/models.rs` and
`chat_completions/thoughts.rs`. A new model that isn't known there is `Never`, except at OpenAI, where it is `Reducible`. Some servers put the thoughts in the answer, between `<think>` marks, so `thoughts.rs` takes them out.

**Claude.** Its answers contain thinking blocks that are valid only if everything before them is sent back unchanged. So
`Original` keeps an answer exactly as it came, next to the text we show, and `claude/talk.rs` sends it back only to the
model that wrote it and only while nothing before it was left out. For the models that support it, `ask` also turns on
the server's own fallback: when a model declines a request, another Claude model may answer.

**OpenAI.** Its newer models use tools only through the Responses API, where a conversation is a list of items. Nothing is
stored at OpenAI (`store: false`), so the thoughts of the model come back encrypted, and `responses/talk.rs` sends them back
with the calls they led to. The list of models doesn't say how much a model can read, so `responses/models.rs` counts on the
least that any of them can.

**Gemini.** Its chat goes through the address that looks like OpenAI's, but the list of models comes from Google's own,
which also says how much each one can read. Every call of a tool comes with a signature and is refused without it later, so
`Original` keeps the signatures too. Calls made by another model get the value Google accepts instead of one.

**Servers of your own.** Ollama and Atomic Chat need no key (`needs_key`), though Atomic Chat may ask for one (`takes_key`).
They can be anywhere in the network, so `providers/address.rs` accepts just the address of a computer and fills in the rest.
A key normally travels only over `https`; `Endpoint::own_network` lets these two send it over `http`, but only to an address
that can't be on the internet.

**Calls written as text.** Some local models don't ask for a tool the way the API expects, but write the call into the answer as
JSON: in a code block, between marks such as `<tool_call>`, or plain. `chat_completions/written/` finds those. While an answer
streams it holds back what may be the start of a call, and lets it go as soon as it can't be one. A call counts only if it
starts its own line and names a tool that was offered, and never if the same lines stand in what the model was given: then it
is quoting a file, not asking. What the model writes after a call is dropped, because it doesn't know the result yet. From
there on it is a call like any other, with the same permissions. Only servers of your own need this; the others sort it out
themselves.

**Skills.** `Skills::find` reads `.agents/skills`, `.claude/skills` and `.claude/commands`, first in the user's home and
then in the project; the first one with a name wins. The service looks again at every message, so an edited skill works
at once. A message such as `/review src/main.rs` is shown as it was typed, but the model gets the text of the skill, and
the session file keeps that text. The model opens a skill by itself with `use_skill`. Both ways give it the right to
read the folder of that skill, and nothing else.

**Agents of the user.** `OwnAgents::find` reads `.agents/agents` and `.claude/agents`, first in the project and then in the
user's home, again at every message. `Crew` puts them next to the two built-in ones, and one of the user's with the name of a
built-in one takes its place. `spawn_agent` names a member of the crew; `Dispatch` asks the crew for it, and the `Member` it
gets says which tools it has, which model its file asks for and what its instructions are. `Allowed` reads the names of tools
that Claude Code uses as well as ours. It can only take tools away: what is left still goes through `permission/`. Plan mode
leaves an agent only the tools that look, and refuses one that has none of those. The service picks the model in
`helpers.rs`: what the user chose in Settings, then what the file asks for (`providers/wanted.rs`), then the model of the
conversation.

**`@` in a message.** `common::mentions` finds the names written after `@`, and both sides use it: the app to color them, the
service to know who was asked for. A path such as `@src/main.rs` is not a name. The message is shown and saved as it was typed;
`Crew::asked_for` adds a note for the model that says which agents to send. The model writes their tasks, because they don't
see the conversation. The list of agents that opens after `@` comes from the service too (`PromptsRead`), built-in ones
included.

**Web pages.** `read_web_page` is a tool that looks, so plan mode and the *Explore* agent have it. `turn/step/web.rs` asks about the
site, then `visit` opens the page: only `http` and `https`, no address with a password in it, at most 4 MB and 30 seconds, and
without cookies. It follows a page that moved only within its site or to one that is already allowed; anything else comes back
as `Answer::Moved` and is asked about. Going from `https` to `http`, or from a public site into a private network, always counts
as another site. `Guard` looks up the names: when a public one leads to a private address, the page isn't opened, so a site
can't use the agent to reach your router. What is near is asked about as such, and only for the session.

`show_page` opens a page for the user instead, and the model only hears that it is open. It asks with the same rules, and one yes for a site covers
both. Helpers don't have it, because it changes what is on the screen. The app sees the finished call as `Applied::PageShown`, and only then does it open the panel; the row
in the conversation is `page_card.rs`.

`html/` is small and our own: `tokens.rs` cuts the page into tags and text, `writer.rs` writes it down as Markdown, and `mod.rs`
leaves out menus, scripts and what is hidden, then keeps the main part when the page says which one that is. Broken HTML never
fails, it only reads worse. Everything goes through once, so a page can't be made to take long. The model is told that the text comes from
the site, and gets as much of it as fits, with the line to go on from; that part comes from the `Shelf`, without a second visit.

**MCP servers.** `Servers` gets the definitions from the service and starts them when an answer begins; `turn/connect.rs` waits for
them 20 seconds at most, shows a card for each new one and asks about those of a project. After that the answer
goes on without the slow ones, and their tools come with a later step. `connection.rs` first tries the newest version of the protocol, which has no
greeting, and falls back to the older one with `initialize`. A program is started without a window and in the same job as
everything else, and its last words are kept, to say why it stopped.

Their tools are named `mcp__server__tool`. Descriptions can be long, so `Offer` measures them against `Budget::served_bytes`: when
they fit, the model gets each tool; when they don't, it gets `find_mcp_tools` and `use_mcp_tool` instead, and looks for what it
needs. What a server says about its own tools is a hint: `only_reads` lets a tool into plan mode, but never skips a question.

**Rules.** `Rules::find` takes the first of `AGENTS.md`, `CLAUDE.md` and `.claude/CLAUDE.md`, adds `CLAUDE.local.md` and
`.claude/rules/`, and puts the user's own rules first. Rules with `paths` are only named, and the model reads them when
it gets to those files. `@file` brings in another file, only from inside the folder and never one with secrets.

## Modules of the desktop app

```text
src/
├── main.rs            starts the app, wakes the copy that is already running, or runs the service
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
| `commands.rs`  | What each `/` command of the app does                                |
| `file_picker.rs` | Opens the system's file and folder windows without blocking the app   |
| `notices.rs`   | Decides when to announce an answer and where                          |
| `service.rs`   | What happens when the service connects, answers or is lost          |
| `settings_file.rs` | Reads and writes `settings.toml`; a file it can't understand is set aside |
| `shortcuts.rs` | Global keyboard shortcuts                                           |
| `window.rs`    | Show, hide to tray, quit, and resizing from the window's edges      |
| `browsing.rs`  | The web page in the panel: starts it, puts it in its place, lets it rest and closes it |

### `state`

`store/` holds what came from the service; `open_session.rs` is the session on the screen. The rest holds what belongs to
the window:

| File           | What it holds                                                       |
| -------------- | ------------------------------------------------------------------- |
| `mod.rs`       | `UiState`, and where you can go back to                             |
| `greeting.rs`  | The line at the top of the New session screen, another one each time |
| `action.rs`    | Everything a user can do                                            |
| `composer.rs`  | The message being written: text, files, folder, branch, model, mode, thinking |
| `suggestions/` | The list that opens after `/` and `@`: `app_command.rs` has the commands of the app, `typed.rs` reads what is at the cursor, `entry.rs` finds what fits, `list.rs` remembers what is selected |
| `dialog.rs`    | The dialog that is open: trust, rename, delete, undo or “not implemented yet” |
| `reply.rs`     | The answer to a question of the agent, until it is sent              |
| `notices.rs`   | The answers to announce                                             |
| `preview.rs`, `panels.rs` | Open tabs; side panels and their sizes                    |
| `site.rs`      | The site of a session: address, title, whether it loads; `address_of` turns what was typed into an address or a search |
| `settings/`, `saved.rs` | Settings and preferences, `mcp.rs` is the form for a server; what is remembered between runs |

A card for a permission or a question takes the keyboard, so `ReplyState` ignores keys for a moment after it opens:
an Enter meant for a message must not become a yes.

### `views`

| Module          | Part of the window                                                     |
| --------------- | ---------------------------------------------------------------------- |
| `titlebar/`     | Navigation, the title of the session, window buttons                    |
| `sidebar/`      | List of sessions; `session_row.rs` is one row                          |
| `session_menu.rs` | The menu of a session, from the list and from the title bar          |
| `home/`         | New session screen: `backdrop.rs` and `beach.wgsl` paint the beach     |
|                 | (it runs under the sidebar), `ferris.rs` is the crab                   |
| `conversation/` | Messages, tool calls, task lists, notices; `plan_card.rs`, `agent_card.rs` and `page_card.rs` are the rows that open a plan, an agent or a web page in the preview, drawn by `reference.rs`, `answer_text.rs` draws the Markdown of an answer, `busy_words.rs` has what is said next to Ferris while the agent works, `changed_files.rs` offers to undo its changes |
| `composer/`     | The text box, the messages that wait above it (`waiting.rs`) and its menus: `attachments.rs`, `workspace_menu.rs` |
|                 | (folder and branch), `mode_picker.rs`, `model_picker.rs`, `thinking.rs`, `suggestions.rs`; |
|                 | `footer.rs` shares the row under the text between them, so a long name never covers its neighbour |
| `requests/`     | The cards that take the place of the composer when the agent asks: `permission.rs`, `question.rs`, `plan.rs` |
| `dialogs/`      | Trust a folder, rename or delete a session, undo changes; `not_yet.rs` stands in for what isn't built, `glass.rs` is the frosted pane they are drawn on |
| `connection.rs` | The connecting card and the “Service unavailable” notice                     |
| `notices/`      | “Answer ready” and “Needs your answer”: `card.rs` is one card, `window.rs` shows them over     |
|                 | other programs                                                         |
| `details/`      | Panel with the environment, agents, MCP servers, processes and changed files; `section.rs` is a list with a name that hides and shows it, `entry.rs` a row of the first three, `more.rs` the *Show more* under them |
| `preview/`      | Panel with changes, a file, a plan, a process, a web page, the conversation of an agent or the list of all agents; `tabs.rs` switches between them |
| `agents.rs`     | How the state of an agent looks and reads, used by `conversation`, `details` and `preview` |
| `plans.rs`      | The same for a plan, used by `conversation` and `preview`              |
| `search/`       | Session search; `matching.rs` ranks the results                        |
| `settings/`     | One file per page; `providers/` and `mcp/` have their own list and detail screens, `prompts/` has the pages of skills and agents, `models.rs` the buttons that choose a model |
| `output.rs`     | Diffs and terminal text, used by `conversation` and `preview`          |

Dialogs over the beach look like frosted glass. egui can't blur what is behind a pane, so the beach does it: `Look::hush`
makes it softer and darker as a dialog opens, and the pane is only translucent.

Each view has a `show` function that takes a `ViewContext`: the store, the UI state, the time and
the list of actions.

### `ui`

`theme/` (colours for the dark and light themes, fonts), `icons.rs`, `widgets/` (buttons, inputs, menus, shimmering placeholders, `fold.rs` for what opens and closes), `text/` (Markdown,
syntax highlighting), `drawer.rs` (side panels that slide and resize), `floating_card.rs` (the detached cards the side panels are drawn on), `motion.rs` (open and close timing) and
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
| `state.rs`       | What Ferris is doing: idle, thinking, working, offline, announcing…        |
| `animation/`     | `acts/` has four acts for each state; `playbill.rs` picks the next one, `actor.rs` plays it, `blend.rs` smooths the change, `pose.rs` describes a body position |
| `model/`         | Turns a `Pose` into parts: `rig.rs` (body), `props/` (laptop, mug, wrench…), `mesh.rs`, `material.rs`, `camera.rs` |
| `render/`        | Draws the parts with `shader.wgsl`; `effects/` paints sparks, notes and confetti |
| `widget.rs`      | The egui widget the views use                                              |
| `pathfinding.rs` | The way around obstacles when he walks home                                |
| `desktop_pet/`   | Ferris on the desktop, while the window is hidden in the tray; `bubble.rs` is what he says |

### `platform`

`mod.rs` is the interface the rest of the app calls. `windows.rs` implements it, and `unsupported.rs` is the fallback for other systems. Only
`windows.rs` and `web/edge/` have `unsafe` code. `tray.rs`,
`single_instance.rs`, `service_process.rs`, `overlay.rs` and `app_icon.rs` do what their names say.

**The web page in the panel.** `web/` is a browser that other parts of the app can use without knowing which one it is: `Browser` starts, goes to an address,
shows itself in a `Place`, and tells its `News`. On Windows it is `web/edge/`, with WebView2, the engine of Microsoft Edge: `engine.rs` starts and tunes it,
`events.rs` listens to it and refuses what a site may not do, `pane.rs` is the small window it is drawn in. On other systems `web/missing.rs` answers that there is none.

The page is drawn by the engine, not by egui. The view only keeps a place for it, an `egui::EmbeddedView` that the page lies above. After each frame egui says where that place is
and what the app painted over it, so `place_page` in `app/browsing.rs` moves the window there and cuts out the menus and hints; when something covers it all, such as Settings, the page is hidden.

There is one engine at most, started when a page is first seen. Out of sight, whatever the reason, it goes through `STAGES`: less memory, standing still, closed. A page that is heard
stays awake. The `Site` of the session remembers the address, so a closed page loads again when it is back on the screen. To add another system, write a `Browser` next to `edge/`.

---

[All pages](README.md)
