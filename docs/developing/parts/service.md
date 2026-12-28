# The service

```text
crates/service/src/
├── lib.rs          `run`: opens the pipe and starts the threads; `Owner` says if an app is waiting on it
├── server/         one reader and one writer thread for each connected app; turns requests into `Input`s
├── sessions/       the sessions, explained below
├── providers/      which providers there are, how they are and what they used
├── search/         which search engine the agent uses
├── releases/       whether there is a new version of the app
├── mcp/            the MCP servers of the user and of the projects
├── consent/        what the user agreed to
├── project/        what can be read from the user's folder, and its git
└── storage/        how things are kept on this computer, and the log
```

| File                     | What it does                                                                 |
| ------------------------ | ---------------------------------------------------------------------------- |
| `providers/mod.rs`       | Checks the providers and chooses the model                                   |
| `providers/provider/`    | One provider: `own_provider/` adds, changes and removes those of the user, `plan.rs` signs in to a subscription and out of it, `address.rs` completes the address of a server in your network or of a provider of the user, `saved.rs` is what is in `providers.toml` |
| `providers/models/`      | `catalog.rs` has the providers we know, `by_name.rs` finds the model a file asks for, `asked_for.rs` the one the user names for an agent, and the list the main agent chooses from, `bounds.rs` says which of them an agent may use |
| `providers/usage.rs`     | What was used in the last 7 days and the newest limits, in `usage.toml`      |
| `consent/folders.rs`     | Which folders the user trusts, in `trusted.toml`                             |
| `consent/command_lock.rs` | Whether commands run in the sandbox, in `command-lock.toml`                 |
| `consent/agent_models.rs` | Which models agents may use, in `agent-models.toml`                         |
| `consent/allowed/`       | What is always allowed in a project: `project_file.rs` is its `.ferris/allowed.toml`, `mod.rs` lets only that count which was approved on this computer, `older_lists.rs` moves the lists of older versions into the projects |
| `consent/per_folder.rs`  | A list for each folder in the app's data: what was approved here, and which servers of projects may start or are off |
| `mcp/mod.rs`             | Keeps the running servers of each folder and stops those nobody uses         |
| `mcp/own_servers/`       | The servers the user added, in `mcp-servers.toml`, and their secrets         |
| `mcp/draft.rs`           | Turns what was written in Settings into a server, or says what is wrong      |
| `mcp/choices.rs`         | Which servers are on, and which of a project may start                       |
| `mcp/shown_servers.rs`   | What the apps see of a server                                                |
| `search/mod.rs`          | The search engine, in `search.toml`, and its key                             |
| `releases/mod.rs`        | Asks once a day, and when the user wants, and keeps the answer in `releases.toml` |
| `project/files/`         | Reads a file for the preview, outside the folder of the session only when the user said so; saves a page changed by hand. `designs.rs` lists the pages in `designs/`, and keeps where they lie on the board in `designs/board.json` |
| `project/workspaces.rs`  | Puts the folders of the sessions and those the user trusts in one list, each folder once |
| `project/git/`           | Runs git: `status.rs` for what changed, `changing.rs` for commits, branches and pushes, `remote.rs` for the page of a new pull request. `branches.rs` reads the branches of a folder from its `.git` files, without running git. `program/` starts git, and [to only look](sandbox.md#what-runs-outside-it) it starts nothing that the repository names |
| `storage/keys.rs`        | API keys, in the credential store of the system; `safe/` asks for it when it is locked, on Linux |
| `storage/saved_passes.rs` | Keeps what came with a sign-in, in pieces, because the credential store takes only short texts |
| `storage/log.rs`         | The lines in the log; messages and API keys never get there                  |
| `storage/saved_file.rs`  | Reads and writes a TOML file; one it can't understand is set aside           |

Several apps can be connected at once. An answer goes to the app that asked; changes go to all of them, except what is said and done inside a conversation: that
goes only to an app that has it open. `ServerEvent::only_where_open` in `common` says which events those are, and `hub/publishing/window.rs` remembers what each app opened last: a session, and a helper or a side chat next to it. With 64 agents at
work, the words of two conversations travel instead of 65. Opening a conversation brings its last messages, so nothing is missed.

**A conversation comes in pages.** `SessionOpened` has the last page: `start_of_page` in `common` goes back until it has about 48 KB or 40 messages, and then to the question
they begin with. What lies before comes as `Earlier`: how many messages, and the cards of agents and plans in them, which the panels need from the start. The app asks for more with `ReadEarlier`, one
page or everything, and gets `EarlierRead`.

**Ten conversations stay in memory.** `hub/opening/letting_go.rs` keeps the last ten that were opened, with those an app shows, those with an agent at work or a message in line, and the lead of each of them.
The others are read from the disk again when somebody needs them. A conversation that couldn't be saved is never let go.

**One thread owns the state.** `sessions/hub/` gets `News`: a request from an app, progress from a running agent, or
the result of a provider check. Agents run on a small `tokio` runtime and only send `News`, so nothing needs
a lock. Each run has a number; news from a run that was stopped is ignored. The hub is one `struct` with its
methods spread by subject:

| In `sessions/`      | What it does                                                                |
| ------------------- | --------------------------------------------------------------------------- |
| `session/`          | One session; `run.rs` is the answer that is being made, `history.rs` what the model is told of what was said; `archive/` has its file on disk, `pages.rs` cuts it into pages, `wording.rs` turns failures into sentences |
| `hub/mod.rs`        | Waits for news and sends each piece where it belongs                        |
| `hub/opening/`      | Opens a conversation and sends its pages; `letting_go.rs` decides which ones stay in memory |
| `hub/requests/`     | Sends each request of an app to the method that answers it: `managing.rs` creates, renames, pins and deletes, `serving.rs` adds, changes, switches, starts and signs in to MCP servers, `signing_in.rs` signs in to a plan |
| `hub/publishing/`   | Sends events to one app, to the others or to all; `window.rs` knows what an app shows, `spending.rs` counts what an answer used, for the session and for the provider, `saving.rs` writes a message down, and says so when that fails |
| `hub/project/`      | What the app does in the folder: `lookups.rs` reads a folder, a file or the skills and agents, or saves a page, on another thread, `changing.rs` changes the mode while the agent works, stops a process and undoes changes, `in_git.rs` runs git on another thread, and refuses to change the branch where an agent works |
| `hub/answering/`    | One answer: `mod.rs` starts it, `working/` runs the agent and closes it in `ending.rs`, `subagents/` keeps the agents it sends |
| `hub/answering/subagents/` | `hiring.rs` makes the session of a helper, `engine.rs` picks its model, `calling.rs` lets one that was done go on, `cards.rs` keeps its card in the conversation of the lead, `letters.rs` writes down who wrote what to whom |
| `hub/answering/starting/` | `preparation.rs` gathers what the model needs, `waiting.rs` keeps what the user writes meanwhile, `side_questions.rs` starts a side chat |
| `hub/answering/content/`  | What the message holds: `progress.rs` writes down what the agent reports, `blocks.rs` changes a message, `pictures.rs` keeps its pictures |
| `hub/answering/asking/`   | `asks.rs` handles questions, `looking.rs` gets the page in the panel from the app |

**Every session has its own choice.** `SessionSummary::choice` holds the model, the mode, the thinking and the effort, and is saved in the first line of the
session. `Choose` changes it, and so does every `SendPrompt`, which brings what the app showed. A yes to a plan or to all edits changes the mode there too.
A session without one follows what the app uses for new sessions. A model that is away stays chosen: an answer then says so, and nothing goes to another provider.

**Messages sent while the agent works.** A `SendPrompt` for a session that is busy goes in its line (`Session::waiting`), and
the apps get the whole line with `WaitingChanged`. Before each step the agent asks `Host::words` for the next message
(`turn/agent_loop/user_messages.rs`). The hub then closes the answer so far, adds the message to the conversation and starts a new answer
in the same run, so changes made after it are counted, and undone, with that message. What still waits when the answer ends
starts the next one. `SendWaiting` stops nothing: it puts the message first
in the line and marks it as urgent, so `Host::called` lets the agent leave even a long command in the background and read it. After a stop or a failure the line stays as
it is. It isn't saved on disk.

**Trusted folders.** The app starts with no folder. When the user picks one, `ReadFolder` answers with a
`FolderAccess`: `Trusted` comes with its branches, `Untrusted` with nothing, because nothing in it is read
before the user agrees. The app then asks (`views/popups/dialogs/permission/trust.rs`) and sends `TrustFolder`. The service decides, not the
app: it refuses a `NewSession` in a folder that isn't trusted. Trust covers the folders inside, and paths are
compared after links and `..` are resolved. The list is kept with the app's data, never in the project, so a
downloaded project can't trust itself.
`DistrustFolder` takes the trust back, together with what was always allowed there, and stops the agents at work in it. From then on `begin`
refuses every message in its sessions, before anything in the folder is opened. `ReadWorkspaces` gives the list for the page of the app; it looks at the branch only in folders that are trusted.

**What is always allowed** is in the project, in `.ferris/allowed.toml`: commands in the sandbox, in the sandbox with internet and without it, sites and tools of MCP servers. A project could bring such a file along, or an agent could write one with a
command, so a line alone gives nothing. `Allowed::add` also keeps a fingerprint of it, for that folder, in `approved-here.toml` of the app's data, which is closed to commands in the sandbox. `Allowed::of` returns the lines that have both; for
the others the user is asked as always. Taking a line out, or the trust back, is enough to be asked again. A `.ferris` that is a link is left alone, and a `.gitignore` inside keeps the folder out of commits.

**Sessions on disk.** `sessions/<id>.jsonl` starts with a header and gets one line for each finished message,
together with what the model must be told about it. Lines are only added, so a crash costs at most the last
one, which is then skipped. Only a new title or a pin rewrites the file, through a copy that takes its place at the
end. Headers are read at start, messages when a session is opened.

**Helpers are sessions too.** An agent sent by another one gets a session of its own, with `parent` set to the one that sent it, so
its conversation streams, is saved and is opened like any other. The conversation of the lead holds a `Block::Agent` for it, the
card, which `subagents/cards.rs` keeps in step with what the helper does. The apps get helpers in the list of sessions and leave them
out of what they show. What belongs to both is kept once, with the lead: a question of a helper shows up in both conversations
and can be answered in either, files it changes are undone from the lead, and what it used counts for both sessions but once for
the provider. Stopping the lead stops its helpers, stopping a helper lets the lead go on, and deleting the lead deletes them all.
In the app, `Store::open` is the conversation in the middle
and `Store::agent` the one of a helper next to it, in the preview panel; `open_the_shown_agent` asks for the second one whenever
its tab comes to the front. Both show it with `conversation::thread`.

**Writing to a helper.** A `SendPrompt` can name a helper too. While it works, the message goes in its line, like one for the lead. When it is done, the service calls it back:
inside the answer of the lead if there is one, otherwise with a run of its own (`Job::Assist`), which asks only that helper. The model it was sent with is kept in its session,
so it goes on with the same one, also after a restart.

**Letters.** What the agents write to each other, and what the user writes to one, is a `Letter`: from whom, to whom, and the text. The session of the lead keeps the last 300, as `Record::Letter` in its file.
An app gets them with `SessionOpened` and then one by one with `LetterWritten`. The one who reads a letter has it in its own conversation too, as a `Block::Letter`.

**The shared list.** The agent crate says which tasks changed, as a `TeamChange`; the service keeps the list in the session of the lead, saves the change as `Record::TeamTasks` and sends it on as
`TeamTasksChanged`. `SessionOpened` has the whole list. When an answer ends or is stopped, tasks that somebody had taken are free again, and the next answer starts with the list as it was left.

**Side chats are sessions too.** `StartAside` makes one with `parent` set to the session it asks about and `aside` in its header. Before each of its answers, `Session::work_so_far`
gives the conversation of the parent up to that moment, with an answer for every call that is still open, and the agent puts the words of the side chat after it. Only those words are saved with it, and
nothing goes the other way. It runs next to the parent and doesn't count as a helper: `helpers_of` leaves it out, so stopping one doesn't stop the other. What it used counts for the
parent too, and deleting the parent deletes it. The app that asked gets `AsideStarted` and opens its tab.

**Providers of the user.** `SaveOwnProvider` brings what was written in Settings. `save_own` completes the address, keeps the key in the credential store under a name of its own (`own-` and the name
of the provider), writes the rest in `providers.toml` and starts a check. The answer goes only to the app that asked: `OwnProviderSaved`, or `OwnProviderRefused` with a sentence. In
`Providers` they stand in the same list as the known ones, so the rest of the service doesn't tell them apart. When the provider has no list of models, or the user wrote some, `with_typed` takes those.

**Subscriptions.** A provider of the catalog with a `plan` has no key but a `PlanLogin`: the `Plan` of the agent crate and the visit to the page, while there is one.
`SignInProvider` starts a visit, gives it up or signs out. The visit runs apart, sends the page to the app that asked (`SignInPage`) and ends as `News::SignedIn`; then the models are
read, like after a new key. The apps see it as `ProviderInfo::plan`, and `is_ready` says if its models can be used. What is kept goes through `SafePasses` into the credential
store, never into `providers.toml` or the log.

**Thoughts.** What a model thinks comes as `Progress::Thought` and is kept in a `Block::Thoughts`, in the place where it was thought. It is open, with
no `seconds`, while the model thinks; the first word of the answer, a tool or the end of the run closes it. When an answer starts over, its thoughts go away with it.
They are only for the user: a message copied as text leaves them out, and the model never gets them back from here.

**Usage.** The agent reports `Progress::Used` after each answer of a model and `Progress::Limits` when one starts. The
session keeps its own total in its file. `providers/usage.rs` keeps a total for each day and provider, and the newest limits of
each model. Providers refill their limits little by little, so `Limit::after` works out what is left now from what was
left then.

**Keys.** They go from the app to the service once, and from there into the credential store. The app only ever gets a
masked hint back. The variables and headers of an MCP server are kept the same way, and the app gets only their names. What was
saved under the old name of the app moves to the new one when it is first read.

**Git.** Everything the user does in the Git tab runs the git that is installed, without a window and without a terminal to ask in,
so a push that needs a password fails with a sentence instead of waiting. A commit takes exactly the files that were chosen, whatever
was staged before. The page of a new pull request is worked out from the address of the remote: no key and no request are needed.

**MCP servers.** `mcp/` decides which servers a folder has: those in its `.mcp.json`, if the folder is trusted, then those of the
user. A server of a project starts only after a yes for exactly that definition, kept as a fingerprint in
`allowed-servers.toml`, so a change to the file asks again. The servers of a folder run once, whatever number of sessions use them, and
stop after 30 minutes without an answer. When something changes, `News::ServersChanged` makes the hub send `McpServers` to all
apps. The app asks for the list with `ReadMcpServers` whenever the folder on the screen changes, and keeps one for each folder.

---

[All pages](../../README.md) · Next: [The agent](agent.md)
