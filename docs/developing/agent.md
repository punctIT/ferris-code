# The agent

| Module         | What it does                                                                    |
| -------------- | ------------------------------------------------------------------------------- |
| `turn/`        | `run`: one answer, from the question to the last word |
| `turn/agent_loop/` | Goes from one step to the next: `connect_servers.rs` starts the MCP servers, `user_messages.rs` reads what the user wrote meanwhile, `team_news.rs` what the helpers sent, `sleeping.rs` waits for commands and helpers without asking the model, `repetition_guard.rs` stops a model that goes in circles, `final_review/` looks back before the end, `shared_tasks.rs` takes the next task of the team |
| `turn/model_calls/` | What is asked of a model besides the next step: `retry.rs` waits and tries again, `summarize.rs` makes room in a long conversation, `draw_picture.rs` has pictures made |
| `turn/step/`   | Does what the model asked for, grouped like the tools: `files/`, `commands/`, `web/`, `user/`, `extensions/`. `tool_card.rs` is what the user sees of it |
| `provider/apis/` | The models, one module for each kind of API: `chat_completions/` for Ollama, Atomic Chat and everything that looks like them, `groq/`, `mistral/`, `deepseek/` and `open_router/` for what is different there, `responses/` for OpenAI, with a key or with a plan, `claude/` for Anthropic, through its SDK, and `gemini/` for Google |
| `provider/transport/` | `http.rs` sends and listens, `events.rs` cuts a stream into events, `endpoint.rs` has addresses and keys, `rate_limits.rs` reads the limits in the headers, `request_queue.rs` lets agents through one by one after a limit |
| `provider/plan/` | The ChatGPT plan of the user: `sign_in.rs` gets into it, `id_token.rs` and `rsa/` check who answered, `account.rs` is what is kept, `site.rs` has the addresses |
| `provider/failure/` | Names what can go wrong; `problem.rs` reads what a provider says when it refuses, `plan.rs` what a plan says |
| `provider/message/` | What is said to a model: `conversation_mark.rs` names a conversation without saying what is in it, `shown_pictures.rs` decides which pictures of a conversation are sent, `drawing.rs` has a `Wish` for a picture and the `Drawing` that comes back. The `drawing.rs` in `gemini/`, `responses/` and `open_router/` says it in the words of each |
| `pictures/`    | Makes a picture small enough, keeps it with the session and turns it into what a model takes |
| `tools/`       | What the model can do, one file for each tool, grouped by what they work with: `files/`, `commands/`, `web/`, `user/` for what it asks or shows the user, `extensions/` for skills and MCP servers, `agents/` for helpers: `spawn_agent` sends one, `share_tasks` gives several a list, `tell_agent` writes to one |
| `tools/files/` | `looking/` lists, searches and reads; `changing/` edits and writes, with `matching.rs`, which finds the place of an edit that was copied a little wrong |
| `tools/action/` | Turns a call into what it wants to do; `scene.rs` is where it happens, `report.rs` what comes back |
| `tools/toolbox/` | The set of tools an agent gets: `kit.rs` holds what the tools of a session share, `role.rs` says who may use which, `allowed.rs` keeps an agent to some of them |
| `subagent/crew/` | Who can be sent: `mod.rs` knows all of them and writes their instructions, `own_agents/` finds the ones the user wrote, `asked_for.rs` finds out whether a message asks for some |
| `subagent/running/` | Sending them: `dispatch.rs` starts and runs one, `team.rs` keeps those that are away, `report.rs` writes what the main agent reads |
| `subagent/post_office/` | Where a team meets: `mod.rs` carries what they write to each other, `mailbox.rs` is what one of them can do with it, `task_claims.rs` hands out the shared tasks |
| `subagent/shared_tasks/` | The list they share: `mod.rs` keeps it, `staffing.rs` finds agents for it, `wording.rs` has what they are told |
| `machine/`     | How many agents and commands this computer can take at once |
| `project/files/` | Changing files: `seen.rs` remembers what the model read, `text.rs` keeps line endings and encoding, `diff.rs` shows the difference, `journal/` can undo it |
| `project/documents/` | Reads a Word document into the same pieces as Markdown (`common::Piece`): `word/` opens the file and reads what is in it, `plain_text.rs` writes it for the model |
| `project/commands/` | Running commands. In `process/`, `shell.rs` prepares the shell, `system/` has the one of each system and holds everything a command started (on Windows, `sh_habits.rs` tells PowerShell 5.1 what `&&`, `||` and `/dev/null` mean, because models write them all the time), `transcript.rs` keeps what it printed, `noise.rs` leaves out what says nothing before the model gets it, `address.rs` sees when a server is ready, `running_command.rs` is one command; `kept.rs` remembers who started one in the background and who was told of its end; `project_lock/` is the sandbox |
| `project/workspace/` | `boundary.rs` decides what is inside the folder, `secrets.rs` which files may hold secrets |
| `sign_in/`     | What a sign-in in the browser needs, for a plan and for an MCP server: `callback_page.rs` waits for the browser to come back, `one_time_secrets.rs` makes the proof, `token_answers.rs` reads what we are given, `PassKeeper` says where it is kept |
| `mcp/`         | MCP servers: `definition/` reads `.mcp.json`, `connection/` greets the server and asks for its tools, `transport/` carries messages to a program (`stdio/`) or an address (`http/`), `tool/` makes the tools look like ours, `servers/` starts the servers, watches them and says how they are, `login/` signs in to those that ask for it |
| `web/address/` | What is an address and which site it belongs to; `network.rs` keeps public names out of private networks |
| `web/reading/` | `visit.rs` opens a page and follows it when it moved, `html/` turns it into text, `page.rs` splits that into lines, `page_cache.rs` keeps the last pages of an answer |
| `web/search/`  | Asks a search engine |
| `web/releases/` | Asks GitHub for the newest release of the app, and says which of two versions is newer |
| `web/site_panel.rs` | Remembers what can be pressed on the page in the panel |
| `permission/`  | The mode, what the user already agreed to, and what still needs a question        |
| `prompts/skills/` | Finds skills, fills in their arguments, writes the list the model sees           |
| `prompts/rules/` | Reads `AGENTS.md` and the other rule files                                       |
| `prompts/markdown/` | What skills, agents and rules share: front matter, reading files from the project or from home (`shelf.rs`), the lists the model sees (`catalog.rs`), cutting a text that is too long, finding out what a file without a description is for (`gist.rs`) |
| `context/instructions/` | `mod.rs` writes the first message, `user_message.rs` completes what the user wrote, `side_question.rs` puts a side chat after the work it asks about |
| `context/budget/` | How much fits; `token_count.rs` guesses how many tokens something takes |
| `context/window/` | Leaves out what doesn't fit |
| `context/summary/` | What stands for the old part of a conversation: `step_log.rs` writes one line for each step without a model, `transcript.rs` tells the old part to a model that writes notes, `kept_facts.rs` has what is kept word for word |
| `fake/`        | A small web server that plays the model in tests, a pretended MCP server, and the site of a plan, behind the `fake-model` feature |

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
| The message is too large     | Sends a quarter less, three times at most                             |
| The conversation doesn't fit | Has the older part summarized first, then goes on                    |
| Something is left undone     | Tells the model once, then goes on                                   |
| The key is rejected, a sign-in is over or a plan is used up | Ends the turn at once                 |

The fixed part of a request always comes first and never changes, because providers don't count what they
have already seen. An API key is only sent over `https`, or to this computer.

**A provider finds again what it has seen.** What it remembers costs much less, often a tenth, but it lies on one of many machines, and the next request has to get there. So each
conversation has a mark, `mark_of`: a hash of the instructions and of the first message, which stays the same while the conversation grows. OpenAI and Mistral get it as
`prompt_cache_key`, OpenRouter as `session_id`. A side chat has the mark of the work it asks about, so it is read from the same place. OpenAI gets the instructions as the first message, from the
*developer*, because newer models read the field `instructions` after the conversation and count it in full each time. When a site refuses the mark, `responses/` asks again without it and
doesn't send it to that model any more. The others need nothing: Claude gets `cache_control`, and the rest look for it by themselves.

From GPT-5.6 on, OpenAI also gets the place where the fixed part ends and the id of its last answer in this conversation, and says why it found nothing (`responses/reuse.rs`). When a long request reused nothing, one line
in `service.log` tells it: how much was sent, how much was kept for later and the reason of the provider, never a word of the conversation. A site that refuses these fields is asked again with the mark alone.

**It can't run forever.** A turn ends after 150 steps, when the last one, two or three steps came for the third time in the same order, or after four answers
in a row whose calls make no sense. The model hears what was wrong with a bad call, so it can correct itself. An answer without a single
word is asked for once more before the turn ends.

**Few steps.** Every step sends the conversation again, so the cheapest one is the one that isn't needed:

- The instructions ask the model to name everything it needs in one step, and to go on until all of it is done.
- The first message of a session carries the date and what is directly in the project folder (`at_a_glance`), so nobody has to list it first. It
  stays in that message and isn't written again later, so what comes before the newest question never changes.
- `search` names a file once, above its lines, and shows the lines around a match when the model asks for them with `around`.
- A change that is refused because the file wasn't read, or changed meanwhile, comes back with what the file holds now, up to 8,000 bytes,
  if the model may read it without a question.
- When the text of an edit isn't in the file, the model sees the closest place with its line numbers.

**The boundary.** Every path from the model goes through `Boundary::locate`. It resolves links, `..` and different ways
to write the same path before it compares, also for files that don't exist yet. `Permissions` then says whether
the user has to agree. The answer comes back through `Host::ask`; a no reaches the model together with the reason.
Files that may hold secrets are asked for one by one, and `search` skips them and says so.

**Permissions.** `Permissions` gives a `Verdict`, and checks in this order:

1. Writing in `.git` is never allowed, nor in `.ferris/allowed.toml`, where the user's own yeses are.
2. In plan mode nothing is changed or run. The tools that do it aren't even offered to the model; `propose_plan` is there
   instead.
3. Outside the folder, ask.
4. A file that may hold secrets, ask, even inside the folder and in every mode.
5. A tool of an MCP server: ask, unless the user always allows that tool here. In plan mode only those that say they just
   look are offered.
6. A command the user always allows, go on. Only exactly the same text counts, so allowing `npm test` doesn't allow
   `npm test && something else`.
7. Otherwise the mode decides: edits are asked for or accepted, commands are always asked for.

Every question after the second step goes through `PermissionMode::allows`, which says yes to all of them in *full auto*. The first step stays: both are closed in every mode.
`ask_user` isn't offered then, and a call that comes anyway gets the answer that nobody is there. Commands still start in the sandbox, and only `outside` leaves it. The app asks before it
turns the mode on, and `PermissionMode::next`, behind `Shift+Tab`, goes around it.

The mode is shared with the running turn, so a change counts from the next step.

**Plans.** `propose_plan` shows the plan and asks through `Host::ask`, like any other permission. In the app `Applied::PlanProposed`
opens it in the preview; a newer plan takes the tab of the one before. A yes carries the mode to
work in (`AskAbout::mode_after`), which the agent, the service and the app all take from the same place. The next step then
has the tools that change things. A no with words goes back to the model, which changes the plan; a no without words makes it
ask what should be different.

**Helpers.** `spawn_agent` sends an `Errand`. `Dispatch::hire` asks the `Host` for a `Helper`, another `Host` with its own place
to report to, and `follow` runs a turn for it with a fresh conversation: only the brief and the task. A helper
has the same permissions and journal as its lead, but its own `Seen`, so it reads a file before it changes it. It can't send
agents, ask the user questions of its own or keep a list. An *explore* helper has only the tools that look,
and `Toolbox::read` refuses the others even if the model asks for them.

**Helpers work next to the lead.** `Team` hands each one to the `Office`, which runs beside the lead in the same turn. `Post` has as many seats as `machine::agents_at_once` finds room for, 8 to 64; the next ones wait for one.
A model that is known to ask for several things in one step waits in the step that sent them, and their last words are the result of the calls. The others hear at once that the helper is at
work, so they can send the next one, and wait when they have nothing left to do. When the user writes during a wait, `Host::called` ends it: the lead reads the message and goes on, for
example by sending another helper. A report that comes later goes to the lead as a `ChatMessage::Report`, before its next step. The turn ends only when all helpers are back, or were stopped. Several may change files in the same project: their
brief says so, and `Journal::write` checks under its lock that the file is still the one that was read, so nobody overwrites what another one wrote.

**They share a list.** `share_tasks` puts tasks on the `Board` of the `Post`, and `Team::share` staffs it: first the agents that tasks are meant for, then those that have already worked on the list and
are done, then new ones called *Agent 1*, *Agent 2*… Nobody hands out the tasks. A helper that is on the list asks `Mailbox::next_task` when it begins and each time it ends one (`turn/agent_loop/shared_tasks.rs`):

| `Next`    | What the helper does                                                                                              |
| --------- | ----------------------------------------------------------------------------------------------------------------- |
| `Task`    | Goes on in the same conversation, with new steps, a new `Guard` and a new `Review`                                  |
| `Later`   | What is left waits for others. It gives its seat away and sleeps until the board changes or somebody writes to it |
| `Nothing` | Ends its turn                                                                                                     |

- The words a task ends with are its result. A task that waited gets the results of those before it, so nobody reads the work again.
- A helper that still waits for an answer it asked for doesn't hand in its task, unless nobody is left who could answer.
- `Post::leaves` gives back the task of a helper that failed or was stopped. After two of them the task is `Failed`.
- The lead gets all results in one note when everybody is back, and what is left if something is. If the user writes before that, it gets the results so far.
- The board says what changed (`Progress::Shared`). The service saves only those tasks and sends them on, so a long list costs nothing while nothing happens.
- `share_tasks` isn't offered in plan mode, nor before a team is expected (see *What a request leaves out* below).

**When there are many.** Sixty-four helpers must not mean sixty-four of everything:

- After a *too many requests*, `Line` lets those who use the same model through one by one, in the order they came, when the wait is over. It is gone as soon as nobody waits.
- Commands wait for a free core (`Commands::seat`), because one build can use the memory of many agents. An agent itself is a conversation and a connection.

**Nobody works before the plan.** In plan mode `spawn_agent` says that it only sends somebody to look, `Dispatch` refuses the kinds that change things, and `Review::holds` sends the first agent back when the user
asked for agents: they belong in the plan. After the yes, the result of `propose_plan` reminds the model to start them. A helper that is called back in plan mode hears that it only looks now.

**They write to each other.** `Post` is the post office of one conversation: a place for the lead and one for every helper, each with the letters it has not read yet. A session
makes its own, and a `Mailbox` knows only the post it came from, so no name leads to an agent of another conversation. `tell_agent` calls `Mailbox::write`, and what happens next depends
on the one it is for:

| It is…      | The letter                                                                                                     |
| ----------- | -------------------------------------------------------------------------------------------------------------- |
| At work     | Is read by `listen` before its next step, together with what the user wrote                                    |
| Done        | Calls it back: `Team` starts its turn again from its last conversation (`Former`), and its report comes as usual |
| Stopped     | Calls it back only if it is from the lead or the user                                                          |
| The user    | Shows it in the team's chat and in the conversation of the helper                                              |

A helper may write to a name that nobody has yet, because some models send one agent at a time and the first is at work before the second exists. `Post` keeps such a letter as
`Unclaimed`: `join` gives it to the first helper with a similar name. When everybody is back and it is still there, `settle` gives it to the only other helper, or else to the lead, so it is never lost.

A letter with `needs_answer` makes its reader owe an answer, and so does a message of the user. Whoever still owes one when its turn ends pays with its last words (`Mailbox::answer`),
so a question is never lost, and a model that forgets to write needs no reminder and no further request.

`ClientRequest::TellTeam` is the user writing in that chat. The service notes the letter at once, then puts the words in the line of every reader (`tell_team`).

When the user writes to a helper that is done and the lead is quiet, `turn::assist` runs the team without asking the model of the lead anything. The report waits for the next question.

**What it costs.** Working together must not cost more than it saves, so:

- Nobody asks whether there is a letter. It goes along with a step that is taken anyway.
- The lead gets `tell_agent` when the user speaks of agents or the first helper starts. The start of the request changes that one time, but no conversation
  without helpers pays for it. A helper always has it, also when it is alone, because the next one may start a moment later.
- Who is in the team stands in a short note after the task, not in the instructions, so these stay the same for all of them.
- A helper that is called back goes on with what it has read, instead of a new one reading it again.
- A letter has 4,000 bytes at most, a helper writes 15, and its teammates call it back 6 times at most. So two of them can't keep each other busy for ever.

**Agents the user asks for have to start.** Some models answer "start two agents that talk" with files that describe them, or with a script that plays them. Four things keep them from it:

- `spawn_agent` and the instructions say that only a tool starts an agent, and that a file in `.agents/agents/` is a kind of agent for later.
- `asked_for.rs` finds such a wish in the message, in several languages and with spelling mistakes, and adds a short note to it. The note only says what to do *if* the user wants agents at work, so a
  wrong guess does no harm.
- `Review::holds` sends the first new file that speaks of agents back, once, while the wish is there and nobody was sent. The user isn't asked about it.
- If the turn is about to end and still nobody was sent, `Review::before_the_end` says so, once.

**What the user writes meanwhile.** `listen` asks `Host::words` before each step and adds every message to the conversation, with a line that says that nothing was
stopped. `Host::called` ends a wait early: the one for helpers for any message (`Attention::Free`), the one
for a command only after *Send now* (`Attention::Busy`), and then the command goes on in the background. After two minutes any message ends that wait too. No request, tool or helper is given up for a message.

**Side chats.** The first message of a request comes from the work of the main session, `beside` adds the words of the side chat, and a note before the last question says what this
is. `Task::is_aside` keeps such a turn from writing a summary, and `Kit::for_a_side_chat` gives it a `Seen` and permissions of its own. `Toolbox::only_looking` leaves only the tools that look, and refuses
the others even if the model asks for them.

**Changing files.** `edit_file` needs a file that the model has read and that hasn't changed since; `Seen` compares
fingerprints, so work done meanwhile in an editor is never overwritten. The old text has to be there exactly once. When it isn't there
letter by letter, `matching.rs` looks for the same lines without the line numbers somebody copied, spaces at the end, typographic quotes, or a different
distance from the left, and moves the new text by as much. Only a single such place counts. `Change::prepare` works out the new text and the
difference for the card, and `apply` checks again before it writes. `Journal` first saves the file as it was. Undo puts
each file back as it was at a question of the user, and leaves alone every file that is no longer what the agent wrote.

**Running commands.** A command gets one pipe for everything it prints, and nothing to read. The model sees the end and
the beginning of a long output, with the middle left out. One that takes longer than `Commands::patience`, two minutes, goes on
in the background, unless the model said after how many `seconds` to stop it. What runs in the background is a `Process`, which `check_command` can read or stop.

The model can name a `folder` of the project; the command then begins with a `cd`, so the card and a yes for ever show exactly what runs. One for the background is watched for 8 seconds, or as long as the model says, and
less when it ends or names an address of this computer, because then the server is ready. `check_command` tells only what is new since the last look, and when there is nothing yet it waits up to 10 seconds for it. A message
from the user ends the waiting.

**Sleeping until something ends.** No model is asked just to see whether something is done. Each command in the background has an `Owner`: the lead or the helper that started it, and its `Nature`:

| `Nature` | What it is | Its end |
| -------- | ---------- | ------- |
| `Work`   | Ends by itself: a build, tests, a download. Also what took over two minutes | Wakes its owner |
| `Server` | Stays on: a server, an app with a window, anything that names an address | Is told at the next step, if there is one. The turn never waits for it |

- When the model ends its answer while its work still runs, `wait_for_news` sleeps on four things at once: the end of a command, a helper that comes back, a letter, a message of the user. There is no timer
  and no request, so three hours cost as much as three seconds. The session is `Activity::Asleep` meanwhile, and counts as busy: *finished* is said only at the real end.
- `tell_the_end` then writes the exit code, how long it took and what the model hasn't read yet, 2,000 bytes when it went well and 8,000 when it didn't, and the turn goes on in the same conversation.
- Helpers sleep the same way, each for its own commands. The lead sleeps until they are back. What a stopped helper leaves running passes to the lead: nobody waits for it, but its end is told.
- A model that looks again anyway, within a minute of its last look, waits longer each time: 1, 4, then 15 minutes, or until there is something to tell.
- If the user stops the agent, the commands go on. Their end is told with the next message, and if they still run the next answer waits for them.

**Commands run in a sandbox.** `Reach` says how far a command gets: `Project`, `Online` (the same with internet) or `Everything`, which is no sandbox at all. The sandbox is `project/commands/project_lock/`, with one
folder for each system, and [Windows and Linux](systems.md#the-sandbox-on-windows) says how each one is built. What both share:

- *Everything is closed until something opens it.* On both systems the command gets a list of places, and what isn't on it can't be reached. A forgotten place is then a command that asks, not a file that leaks.
- `surroundings/` makes that list: a home folder of its own in the temporary folder, and to read, the tools the user has in theirs (`tools.rs`). It leaves out variables that look like a key (`secrets.rs`).
- `Room` holds what lives as long as the command. `Room::wish` tells what a command tries and can't do while it still runs, and `Room::let_online` gives it the internet without starting it again. On Linux both
  do nothing, because there a command without internet has an error in a moment, and its network can't be changed later.
- `needs/` knows by name what will want more (`at_least`), so the user is asked once, before it starts. `System` has what differs between the systems.

**What the sandbox stops isn't left to the model**, because small ones take a refusal for an error of the command and try something else. `turn/step/commands/needs_more.rs` looks at three things: the wish of
a command that still runs, the `SIGNS` of a refusal in what it wrote and `SIGNS_OF_NO_INTERNET`. Then the app itself asks, and after a yes the same command goes on, or runs again in the same step. The model sees only the last result. A no is told to the model with
the output, and is remembered for that command as long as the session is open.

| `Concern`       | When                                                  |
| --------------- | ----------------------------------------------------- |
| `RunsLocked`    | Before a command starts in the sandbox                |
| `RunsOnline`    | Before one that is known to need the internet         |
| `RunsCommand`   | Before one that starts without the sandbox            |
| `WantsInternet` | One in the sandbox tried to go online                 |
| `LockStoppedIt` | One in the sandbox needs more than the internet       |

A yes for ever is kept with its `Reach` and never counts for more than that; for less it does. The model can say from the start what a command `needs`: `internet` or `outside`. In full auto nobody is asked: the internet is given, but the sandbox is left only when the
model says `outside` itself, and `LIMITS` in the output tells it so. Leaving the sandbox stays something somebody decided.

Where there is no sandbox, `project_lock/missing.rs` says so, the setting isn't shown, and the question says that the command can do anything.

**Looking back.** `Review` watches the calls of a turn. Before the turn ends it looks for steps that never began, a command that failed after a change, three edits or two changed
files that nothing looked at since, and last words that end with a colon. A list where only the active step is left is closed by the app itself, without another request. All of it is known without a model, so a turn with nothing left ends as fast as before. Otherwise one message says what
is missing, and the turn goes on. It happens once for each message of the user, never in plan mode or in a side chat, and not after a question or a refusal.

**What fits.** `Budget` takes the smaller of the context window and the limit per minute. For a model in the user's own network, `window_now` in the service
reads the window again before each turn, because such a model can be loaded with another one at any time. Results of tools, rules and the
lists of skills and agents each get a share of it. A result that comes again word for word is sent once, and a short line stands in its other places. When a conversation doesn't fit, `window/` goes from what is easy to find again
to what isn't: a file that was read again later, then old results and the text of old edits, first cut and then left out (`cutting.rs`, `forgetting.rs`). Then it leaves out the oldest questions together with everything that belongs to them, so a call never loses its
result. If the newest step alone is too much, its pictures go first and then its longest results are cut in the middle, so a request always fits
unless the question itself is too long.

**What a request begins with.** Providers keep the start of a request for a few minutes and charge a small part for it the next time, as long as it is the same to the letter. So a step only adds to the end: the instructions go from what is
the same for everyone to what belongs to the project, the date and the list of files stand in the first message, and nothing older is touched while there is room. When there isn't, `fit` goes down to two thirds at once, so the start changes
once and not at every step. `turn/tests/project/same_start.rs` watches over it.

**What a request leaves out.** Every step sends the whole conversation again, so what isn't needed costs as many times as there are steps after it.

- *Tools.* `share_tasks` and `tell_agent`, and what `spawn_agent` says about working together, are offered only when `Mailbox::expects_a_team`: the user spoke of agents, or one was sent.
- *Output of commands.* `commands/process/noise.rs` counts the lines about progress and drops them, and tells a repeated line once. `system/windows/error_text.rs` drops what PowerShell adds around an error, never the error itself: when nothing would be left, everything stays.
  Lines that speak of trouble always stay.
  After that at most 10,000 bytes reach the model from a command that went well and 20,000 from one that didn't. The user sees all of it in the app.
- *Lists of files* come by folder: the folder once, then the names in it.

**How long a conversation may get** depends on the model. `Budget::room` is three quarters of what it can read, counting at most 200,000 tokens: 6,000 for a window of 8,000, and 96,000 for one of 128,000. Where nothing is reused it is a quarter, but at
least 20,000. Too little room costs more than it saves: the agent forgets what it has just read and reads it again.

Some providers don't say how much their models read. For a provider of their own, the user can write it in Settings. Otherwise `Budget` counts on 32,000 tokens, or 16,000 for a computer in the user's own network (`Endpoint::is_at_home` goes by the address: a provider the user added may be on the internet). If that is too much, the provider refuses the request and usually names the real number.
`Failure::TooLarge` carries it, `Window::fit_in` goes by it at once, and `learn_window` saves it for the next time. `Progress::Filled` tells the app at each step how full the room is, which is the *Context* in the right panel.

**Where nothing is reused.** Some places count the whole conversation in full at every step. `Line` notices it after four long requests in a row without any reuse, and one that reuses something changes its mind. Until then
`window/long_looks.rs` leaves only the beginning of long files, lists, searches and web pages that are more than six steps old, several at once and only when it is worth it. The model can look at them again. What a command
printed, reports of agents and the files the agent changes in this conversation stay whole.

`token_count.rs` guesses the tokens from the letters; digits and letters with accents count more. After each answer `Window::learn` compares the guess with
what the provider counted and corrects the next ones. A picture costs what `Abilities::a_picture` says for that model, because providers differ a lot:
the same one is about 800 tokens in one place and 2,048 at Groq. A budget under 16,000 tokens is *tight*: then `check_command` is offered only while a
command runs in the background, `use_page` only after a look at the page, and older looks are left out at once.

**Summaries.** Before anything is left out, `Window::parting` splits the conversation: the older part, and what must stay as
it is, namely the current question and as many of the last steps as fit in a third of the room. If the older part is worth it, `make_room` puts a `ChatMessage::Summary` in its place with `Window::replace`.
Usually nobody is asked for it: `summary/step_log.rs` writes one short line for each step, with what was run and how it ended, what was changed and what was looked at. A later log goes on from the earlier one and shortens its
oldest lines, and what happened several times is told once, with a count. Only when it no longer fits in a fifth of the room, after many dozens of steps, `summarize` has the model write notes, and the next log goes on from those. What matters most is never left to either, so `Kept` collects it apart: the first
message and its answer, the later messages of the user, the approved plan, the list of steps and the changed files. The next summary reads them back from the older one, so they
survive any number of summaries. When that fails, or the notes run wild, the turn goes on
with what fits, and doesn't try again. The host hears about the summary only after the next answer came, so a model that can't go on never replaces the
conversation with its notes.

**Models without tools.** `Abilities` knows some of them by name; the others are found out when they answer with `Failure::NoTools`, and `SavedModel::refuses_tools`
remembers it. They can be chosen only in chats, and an answer in a project doesn't start with one. The session file keeps every message; when it is opened, the model gets only what
comes from the last summary on. `/compact` always asks the model for notes, with `turn::compact`, without a question.

**Thinking.** The list of models says for each one if it thinks, `Never`, `Optional` (it can be turned off) or `Always`, and which levels
of effort it knows (`RemoteModel::efforts`). `Choice` holds what the user wants, a switch and an `Effort`, and comes with every message
(`HowToAnswer`). `Choice::effort_of`, in `common/src/providers/effort.rs`, finds the closest level the model has, so the app shows exactly what is sent.
`providers/mod.rs` of the service turns it into `Question::thought`: `Off`, `At` a level, `Usual`, or nothing, and then the
model does what it does by itself. An agent from a file can have its own `effort`; the others take the one of the conversation. Each API is told in its own way, in its own module. Only Claude and Gemini say which models
can think; for the others it is worked out from the name, and so are most levels, in `groq/models.rs`, `responses/models.rs` and
`chat_completions/answer/thoughts.rs`. Mistral, DeepSeek and OpenRouter say it in their lists. A new model that isn't known there is `Never`, except at OpenAI, where it is `Always`. Some servers put the thoughts in the answer, between `<think>` marks, so `thoughts.rs` takes them out.

**What it thinks.** Whatever the shape, thoughts are heard apart from the answer, as `Heard::Thought`: `Delta::thoughts` knows the fields the different servers use,
`thoughts.rs` those between marks, and Claude and OpenAI are asked for a readable summary, which costs nothing more, because the thoughts are paid for either way.
OpenAI gives it only to verified organizations; when it refuses, `responses/mod.rs` asks again without it, then without the encrypted thoughts if it has to, and remembers for each model what worked until the next start.
Gemini doesn't send its thoughts through the address we use. `summarize` keeps its own to itself.

**Claude.** Its answers contain thinking blocks that are valid only if everything before them is sent back unchanged. So
`Original` keeps an answer exactly as it came, next to the text we show, and `claude/talk.rs` sends it back only to the
model that wrote it and only while nothing before it was left out. For the models that support it, `ask` also turns on
the server's own fallback: when a model declines a request, another Claude model may answer.

**OpenAI.** Its newer models use tools only through the Responses API, where a conversation is a list of items. Nothing is
stored at OpenAI (`store: false`), so the thoughts of the model come back encrypted, and `responses/talk.rs` sends them back
with the calls they led to. The list of models doesn't say how much a model can read, so `responses/models.rs` counts on the
least that any of them can.

**The ChatGPT plan.** The same Responses API, paid by the subscription of the user, the way OpenAI describes for open source apps. `Plan` is one handle shared by everything
that asks a model: `Api::ChatGpt` makes `Provider` get a token from it, instead of a key, for every request.

- `sign_in.rs` opens the page of OpenAI through the app, with a proof (PKCE), a `state` and a `nonce`. The browser comes back to a free port of this computer with a code and
  the name this copy of the app got there. The answer counts only when its `id_token` is signed by OpenAI, for us, and has our `nonce`, and when the plan was really allowed.
- `rsa/` leaves the signature to Windows, or to OpenSSL on Linux. On another system nothing passes, so nobody can sign in there.
- A token lasts about an hour. It is renewed shortly before, or once when it is rejected, by one request even if many agents need it, and on a task of its own: a stopped answer
  must not lose the new one, because the old one no longer works.
- It goes only to the address in `PlanSite`, never to one from the settings.
- The plan takes fewer fields than the API, so `talk.rs` leaves out what it refuses. The list of models is its own too, in `plan_models.rs`.
- `Failure::PlanUsedUp` and `Failure::SignInNeeded` are told apart from a limit and a rejected key, because the user has something else to do about them.

**Gemini.** Its chat goes through the address that looks like OpenAI's, but the list of models comes from Google's own,
which also says how much each one can read. Every call of a tool comes with a signature and is refused without it later, so
`Original` keeps the signatures too. Calls made by another model get the value Google accepts instead of one.

**Mistral, DeepSeek and OpenRouter.** They speak the language of `chat_completions/`, with differences that `Keep` and `Reader` know about. All
three want the thoughts of earlier answers back, each in its own shape: DeepSeek as `reasoning_content`, with every answer or it
refuses the conversation; Mistral as pieces of the text; OpenRouter as `reasoning_details`, exactly as they came. Mistral takes only
calls whose id has nine letters or digits, and wants an answer between the result of a tool and the next question. The list of OpenRouter is public, so the
key is checked apart, and only models with tools are kept.

**Pictures.** `Album` makes a picture at most as big as a model looks at, and keeps it under `pictures/`, named after what is in it,
so the same picture is there once. A message holds only the name of the file. `Viewer` sends the newest ones, as many as the model takes,
and a sentence in place of the others or for a model that can't see. Groq takes pictures only from the user, so there the picture a tool found comes
in a message after its result.

**Pictures a model makes.** `RemoteModel::draws` marks the models that only make pictures. When one of them is chosen, the turn is `turn::draw`: the last message is the `Wish`, with its pictures or, when it has
none, the last one made. A model that writes gets the tool `make_picture` when its provider has a painter (`Provider::painter_for` in the service; at OpenRouter only one from the same maker), so
what the user says goes to nobody new. `Album::keep_whole` keeps the picture as it came, for the user to save, and a small one next to it for models. What was made goes back to a model with the next
message of the user, because an answer can't hold pictures everywhere. The app hears about it as `Progress::Picture`, or as the result of the tool.

**Servers of your own.** Ollama and Atomic Chat need no key (`needs_key`), though Atomic Chat may ask for one (`takes_key`).
They can be anywhere in the network, so `providers/provider/address.rs` of the service accepts just the address of a computer and fills in the rest.
A key normally travels only over `https`; `Endpoint::own_network` lets these two send it over `http`, but only to an address
that can't be on the internet.
A provider the user added in Settings (`ProviderKind::Own`) goes by the same rule. It speaks through `chat_completions/` or `claude/`, whichever its `Speaks` says.

**Calls written as text.** Some local models don't ask for a tool the way the API expects, but write the call into the answer as
JSON: in a code block, between marks such as `<tool_call>`, or plain. `chat_completions/answer/written_calls/` finds those. While an answer
streams it holds back what may be the start of a call, and lets it go as soon as it can't be one. A call counts only if it
starts its own line and names a tool that was offered, and never if the same lines stand in what the model was given: then it
is quoting a file, not asking. What the model writes after a call is dropped, because it doesn't know the result yet. From
there on it is a call like any other, with the same permissions. Only servers of your own need this; the others sort it out
themselves.

**Skills.** `Skills::find` reads `.agents/skills`, `.claude/skills` and `.claude/commands`, first in the user's home and
then in the project; the first one with a name wins. The service looks again at every message, so an edited skill works
at once. A message such as `/review src/main.rs` is shown as it was typed, but the model gets the text of the skill, and
the session file keeps that text. The model opens a skill by itself with `use_skill`. Both ways give it the right to
read the folder of that skill, and nothing else. `skills/studio.md` is part of the app: it comes last, so a skill of the user
or of the project with the same name wins. The model starts it too, when the user asks for a design in their own words.

**Agents of the user.** `OwnAgents::find` reads `.agents/agents` and `.claude/agents`, first in the project and then in the
user's home, again at every message. A file without a `description` counts too, with its `gist` in that place; only an empty one and a readme are left out. `Crew` puts them next to the two built-in ones, and one of the user's with the name of a
built-in one takes its place. `spawn_agent` names a member of the crew; `Dispatch` asks the crew for it, and the `Member` it
gets says which tools it has, which model its file asks for and what its instructions are. `Allowed` reads the names of tools
that Claude Code uses as well as ours. It can only take tools away: what is left still goes through `permission/`. Plan mode
leaves an agent only the tools that look, and refuses one that has none of those. The service picks the model in
`hub/answering/subagents/engine.rs`: what the user chose in Settings, then what the file asks for (`providers/models/by_name.rs`), then the model of the
conversation. The model that a message names comes before all of them.

**Which models an agent may use.** `Bounds` (`providers/models/bounds.rs`) is what the user allows in Settings, together with the provider and
the model of the lead's own run: `SameModel` unless they say otherwise, `SameProvider` or `AnyModel`. The lists that a model is looked up in are cut to it, and
`engine_on`, the only way to an engine other than the lead's, checks it once more. An agent that goes on after it was done is checked again too, because the user
or the lead may have changed models since. The main agent sees only the models it may give away, and `OtherModels::Locked` adds one sentence to `spawn_agent` when there
are others, so that it can tell the user where to allow them.

**`@` in a message.** `common::mentions` finds the names written after `@`, and both sides use it: the app to color them, the
service to know who was asked for. A path such as `@src/main.rs` is not a name. The message is shown and saved as it was typed;
`Crew::asked_for` adds a note for the model that says which agents to send. The model writes their tasks, because they don't
see the conversation. The list of agents that opens after `@` comes from the service too (`PromptsRead`), built-in ones
included.

**Web pages.** `read_web_page` is a tool that looks, so plan mode and the *Explore* agent have it. `turn/step/web/mod.rs` asks about the
site, then `visit` opens the page: only `http` and `https`, no address with a password in it, at most 4 MB and 30 seconds, and
without cookies. It follows a page that moved only within its site or to one that is already allowed; anything else comes back
as `Answer::Moved` and is asked about. Going from `https` to `http`, or from a public site into a private network, always counts
as another site. `Guard` looks up the names: when a public one leads to a private address, the page isn't opened, so a site
can't use the agent to reach your router. What is near is asked about as such, and only for the session.

`show_page` opens a page for the user instead, and the model only hears that it is open. It asks with the same rules, and one yes for a site covers
both. Helpers don't have it, because it changes what is on the screen. The app sees the finished call as `Applied::PageShown`, and only then does it open the panel; the row
in the conversation is `page_card.rs`.

`see_page` lets the model look at that page. Through `Host::page` the hub sends the app that shows the session a `PageWish`, `app/browsing/glance.rs` waits
until the page stands still, and `platform/web/edge/page/glimpse.rs` runs `platform/web/scripts/outline.js`: the text from the top of the screen on, as much as the wish allows, with a number on
each item. Square brackets in the text of the page become round ones, so a page can't make up numbers. What is hidden is left out. A picture comes only when the model asks for it. All
that comes back as a `PageSeen`; only then is the user asked, with the address the page really has. The picture is in a file that is deleted as soon
as it is read, also after a no. This yes is apart from the one for reading, because the page may show what only the user can see, and lasts for the
session at most. With `look`, `show_page` does both in one step, which saves a request.

`use_page` presses, writes or scrolls, and gives the page after that in the same result. The question comes first here, with the name of the item from
the last look (`Panel`). The wish then carries a `PageAct`; `platform/web/edge/page/hand.rs` finds the item with `scripts/find.js`, which refuses what is gone, turned off or
covered, and sends real mouse and keyboard input through the engine, so videos may start. The act names its site: when the panel shows another one by then, nothing is pressed. When it lands
on another site, the model gets that page only after a new question. Fields for secrets are refused both by the agent and by `scripts/fill.js`. If the user stops the answer, the wish is dropped.

`search_web` asks the engine chosen in Settings: Exa through its open MCP server, or with a key through its API, Tavily and Brave with a key.
What comes back are titles, addresses and a few lines, at most six; to read more, the model opens the page, which is asked about like any other.

`html/` is small and our own: `tokens.rs` cuts the page into tags and text, `writer.rs` writes it down as Markdown, and `mod.rs`
leaves out menus, scripts and what is hidden, then keeps the main part when the page says which one that is. Broken HTML never
fails, it only reads worse. Everything goes through once, so a page can't be made to take long. The model is told that the text comes from
the site, and gets as much of it as fits, with the line to go on from; that part comes from the `Shelf`, without a second visit.

**MCP servers.** `Servers` gets the definitions from the service and starts them when an answer begins; `turn/agent_loop/connect_servers.rs` waits for
them 20 seconds at most, shows a card for each new one and asks about those of a project. After that the answer
goes on without the slow ones, and their tools come with a later step. `mcp/connection/` first tries the newest version of the protocol, which has no
greeting, and falls back to the older one with `initialize`. A program is started without a window and in the same job as
everything else, and its last words are kept, to say why it stopped.

**Signing in.** When an address answers 401 or says that the rights aren't enough, `mcp/login/` finds out where to sign in, as the standard of MCP
says: `challenge.rs` reads the answer, `endpoints.rs` the two pages that say who may let us in and how. `app_registration.rs` introduces ferris-code there, once for each
sign-in, and `access_pass.rs` keeps what we get and renews it. The browser part is in `sign_in/`, shared with the ChatGPT plan.
The app only opens the page. It stops, instead of trying something weaker, when:

- a page isn't `https`, unless the server is on this computer;
- the server says it is another one, or the answer comes from another site than the one that was asked;
- the site doesn't take a proof (PKCE with `S256`), or doesn't let new apps introduce themselves.

There is one `Login` for each address, shared by all sessions, and it renews a pass once even if many tools need it at the same moment.
A key that the user wrote always comes first: then none of this happens.

Their tools are named `mcp__server__tool`. Descriptions can be long, so `Offer` measures them against `Budget::served_bytes`: when
they fit, up to 16,000 bytes, the model gets each tool; when they don't, it gets `find_mcp_tools` and `use_mcp_tool` instead, and looks for what it
needs. What a server says about its own tools is a hint: `only_reads` lets a tool into plan mode, but never skips a question.

**Rules.** `Rules::find` takes the first of `AGENTS.md`, `CLAUDE.md` and `.claude/CLAUDE.md`, adds `CLAUDE.local.md` and
`.claude/rules/`, and puts the user's own rules first. Rules with `paths` are only named, and the model reads them when
it gets to those files. `@file` brings in another file, only from inside the folder and never one with secrets.

---

[All pages](../README.md) · Next: [The desktop app](desktop-app.md)
