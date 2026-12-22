# ferris-code

A coding agent for the desktop, written in Rust, with a small 3D crab for company. The app itself is
called **rust-code**.

> **Early days.** The agent can look through your project, change files and run commands, always with your
> approval, can show you a plan first, and can send helper agents. The terminal app is a placeholder.

## Run it

You need Rust 1.95 or newer.

```sh
cargo run --release -p rust-code-gui
```

The app starts everything else it needs, and closes it again when you quit. Closing the window can also
hide the app in the tray, where it keeps working; use **Quit** in the tray menu to stop it.

### Connect a model

Open **Settings → Providers** and pick one:

- **Groq** has a free plan. Make a key at [console.groq.com/keys](https://console.groq.com/keys) and paste
  it there. The free plan allows about 8,000 tokens a minute; when they run out, the app waits and goes on
  by itself.
- **Claude** is paid by use; there is no free plan. Make a key at
  [platform.claude.com/settings/keys](https://platform.claude.com/settings/keys). Two things to know: the newest
  models need the standard 30-day data retention, and when one of them declines a request, Anthropic may answer
  with another Claude model instead.
- **OpenAI** gives you the models behind ChatGPT. Make a key at
  [platform.openai.com/api-keys](https://platform.openai.com/api-keys). It is paid by use, and a ChatGPT subscription
  doesn't include it: the two are billed apart.
- **Gemini** needs a key from [aistudio.google.com/apikey](https://aistudio.google.com/apikey). What it costs, and which
  models you may use without paying, depends on your Google project.
- **Ollama** and **Atomic Chat** run models on your own computer, without a limit. What you write stays in your
  network, as long as the model you pick runs there.

What you write in a conversation, and what the agent reads to answer it, is sent to the provider you chose.

#### A model on another computer

The model can also run on a stronger computer in the same network:

1. On that computer, start Atomic Chat, load a model, and set the host of its local API server to `0.0.0.0`, so other
   computers can connect. When Windows asks, allow it on private networks. For Ollama, set `OLLAMA_HOST=0.0.0.0`.
2. Find the address of that computer with `ipconfig`. It looks like `192.168.1.20`.
3. Here, open **Settings → Providers → Atomic Chat**, write that address and press **Connect**. The rest of the address,
   `http://` in front and `:1337/v1` at the end, is filled in for you.
4. If you set an API key there, write it here too.

What travels between the two computers isn't encrypted, so use this only in a network you trust. When the other computer is
off, rust-code looks for it every 30 seconds and goes on when it is back. Pick a model that can use tools; without them it
can talk, but it can't read or change files. Some local models, such as Qwen2.5 Coder, write what they want to do as JSON in
the answer; rust-code recognizes that and does it, after the same questions as always.

## What the agent can do

Choose a folder under the text box, say that you trust it, and ask. The agent lists files, searches them and reads
the parts it needs, changes files, runs commands, and shows every step.

It asks you first when it wants to:

- **change a file**: you see the difference before you agree;
- **run a command**: you see all of it, every time;
- open something **outside** the folder;
- open a file that may hold **secrets**, such as `.env` or a private key, even inside the folder.

You can say yes once, a longer yes, or no and what to do instead. The longer yes depends on the question: accept every
edit from now on, always allow exactly this command in this project, or don't ask again in this session. The agent can
also ask you a question of its own, with answers to pick from.

The mode under the text box says how much it may do by itself, and you can switch while it works:

| Mode                | Reads files | Changes files | Runs commands |
| ------------------- | ----------- | ------------- | ------------- |
| Ask before edits    | Yes         | Asks          | Asks          |
| Auto-accept edits   | Yes         | Yes           | Asks          |
| Plan mode           | Yes         | No            | No            |

The agent never writes inside `.git` with its file tools.

**Plan mode.** The agent looks around, asks what it needs to know and shows you a plan. Nothing changes until you agree. You
can say yes and be asked before each edit, yes and accept every edit, no, or write what should be different. After a yes it
starts working in the mode you picked.

**Thinking.** Some models can think before they answer. When yours can, there is a small bulb next to its name under the text
box, and pointing at it shows the word. Click it to light it up or to turn it off, for quick, short answers. Some models
always think: for most of them the bulb then means more or less thinking, and for the few that can't change it stays lit. Models that can't think don't have one.

**Helper agents.** To look through many files, or for a piece of work that stands on its own, the agent can send another one,
which has its own conversation and comes back with a report. That keeps the main conversation short. An *Explore* agent only
reads; a *General* one can also change files and run commands, and asks you just like the main agent does. The panel on the
right lists them, those at work first. Click one to see its conversation next to yours: what it read, what it wrote and which
commands it ran. Drag the edge to make it wider. You can stop each one on its own.

Type `@` in a message to ask for one yourself. You can also add your own, for a kind of work you need often: see [Your own agents](#your-own-agents).

They use the model of the conversation unless you pick others in **Settings → Agents**, one for each kind. That model
can be from another provider: Claude can lead while Gemini or a local model does the searching. How many work at the same time
depends on the limit of that provider: one at a time on a free plan, or when it doesn't say what the limit is, and up to four
on a large one. Only one of them changes files at any moment.

**Long conversations.** When a conversation no longer fits what the model can take, the agent first writes a summary of the
older part and goes on from there. You still see everything, with a **Summary** row where it happened; open it to read what
the model remembers. Type `/compact` to do it yourself. A summary is a request like any other, so it uses some of your limit.

> **A command you approve runs with your rights.** It can reach outside the folder and change anything you can. Read it
> before you agree, and more carefully before you always allow it.

**Undo.** Under an answer that changed files there is an **Undo** button. It puts those files back as they were before
the answer, together with what later answers changed. A file that you or a command changed since then is left alone,
and nothing a command did can be undone here.

**Commands in the background**, such as a server, stay in the *Processes* panel, where you can read what they print and
stop them. Stopping a command, or closing the app, also ends everything it started.

A session can be renamed (`F2`), pinned and deleted from its **…** menu, or with a right click in the list.

### What it costs

**Settings → Usage**, or `/usage`, shows for each provider how many tokens and requests went into this session, today and
the last 7 days, and how much of your limits is left. The app counts what providers report at the end of an answer, so
an answer you stop halfway may be missing, and so is anything you use outside rust-code.

What is left comes from the provider too. Groq reports your requests for the day and your tokens for the minute, but not
the tokens left for the day. Claude and OpenAI report only limits for the minute, and Gemini reports none; your budget is in
your account, and the page has a link to it.

### Commands and skills

Type `/` at the start of a message to see everything you can start from there: commands of the app, such as `/rename`
or `/settings`, and your own **skills**. Type `@` anywhere in a message to pick an agent.

A skill is a Markdown file with instructions, in a folder that has its name:

```markdown
---
description: Reviews my changes before a commit
argument-hint: "[file]"
---
Look at $ARGUMENTS.
Find bugs, unclear names and missing tests.
Start with the most important problem.
```

| Where                                | Who can use it                   |
| ------------------------------------ | -------------------------------- |
| `.agents/skills/review/SKILL.md`     | Everyone who works on the project |
| `~/.agents/skills/review/SKILL.md`   | You, in every project            |

Skills and commands made for Claude Code work too: `.claude/skills` and `.claude/commands` are read from the same two
places. When two have the same name, yours comes before the one in the project. The model also sees the names and
descriptions, and can open a skill by itself when it fits.

| In the front matter              | What it does                                                          |
| -------------------------------- | --------------------------------------------------------------------- |
| `description`, `when_to_use`     | What the skill is for. Without them, the first words of the text       |
| `argument-hint`                  | What to write after the name                                          |
| `arguments`                      | Names for the arguments, to use as `$name`                            |
| `disable-model-invocation: true` | Only you can start it                                                 |
| `user-invocable: false`          | Only the model can open it                                            |

In the text, `$ARGUMENTS` is everything you wrote after the name, `$0`, `$1`… are its words, and
`${CLAUDE_SKILL_DIR}` is the folder of the skill. Other fields, such as `allowed-tools` or `model`, are ignored for
now, and a skill never runs commands by itself.

### Your own agents

An agent is a Markdown file too: what it is for at the top, then how it should work.

```markdown
---
description: Reviews a change and reports what is wrong
tools: Read, Grep, Glob
model: opus
---
Read the files that changed and the code that uses them.
Look for bugs first, then for missing tests.
Report each problem with the file and the line.
```

| Where                            | Who can use it                    |
| -------------------------------- | --------------------------------- |
| `.agents/agents/reviewer.md`     | Everyone who works on the project |
| `~/.agents/agents/reviewer.md`   | You, in every project             |

Agents made for Claude Code work too: `.claude/agents` is read from the same two places, with the folders inside. When two
have the same name, the one of the project comes first. The main agent sees the names and descriptions and sends one when it
fits. To ask for one yourself, type `@` in a message, pick it from the list and write what it should do, for example
`@reviewer look at src/main.rs, then ask @explore who uses it`. The built-in ones are in the list too, and in plan mode only
those that look. **Settings → Agents** shows them all, with what each can do, and there you can give one another model.

| In the front matter          | What it does                                                                     |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `description`                | What the agent is for. A file without it is not an agent                         |
| `name`                       | Its name. Without it, the name of the file                                       |
| `tools`                      | The only tools it gets: `Read`, `Grep`, `Glob`, `Edit`, `Write`, `Bash`. Without it, all of them |
| `disallowedTools`            | Tools it doesn't get                                                             |
| `model`                      | A model you have connected, such as `opus` or `gpt-oss-120b`. Without it, or with `inherit`, the one of the conversation |
| `permissionMode: plan`       | It only looks                                                                    |

A file can take tools away from an agent, never give it more rights: it asks you before edits and commands like every other
agent, and in plan mode it only looks. When the file names a Claude model and Claude isn't connected, the agent uses the model
of the conversation. Any other model that can't be used stops the agent, and the main one tells you. Other fields, such as
`skills`, `hooks`, `mcpServers` or `maxTurns`, are ignored for now, and so are tools that rust-code doesn't have.

### Rules for a project

Write what the agent should always know about a project in `AGENTS.md`, or in `CLAUDE.md` if you already have one. It
is read again for every message.

| File                                         | When it is used                                          |
| -------------------------------------------- | -------------------------------------------------------- |
| `AGENTS.md`, else `CLAUDE.md`, else `.claude/CLAUDE.md` | Always                                       |
| `CLAUDE.local.md`                            | Always; keep it out of git                               |
| `.claude/rules/*.md`                         | Always, or only for the files named under `paths`        |
| `~/.agents/AGENTS.md`, else `~/.claude/CLAUDE.md` | In every project                                  |

A line can bring in another file of the project with `@docs/style.md`. Keep rules short: they take room from the
conversation, and on a small plan long ones are cut.

## Where your data is

| What                         | Where                                                             |
| ---------------------------- | ----------------------------------------------------------------- |
| API keys                     | The credential store of your system (Credential Manager on Windows), never in a file |
| Conversations                | `sessions/`, one file each                                        |
| Providers and their models   | `providers.toml`                                                  |
| Folders you trust            | `trusted.toml`; delete a line to be asked again                   |
| Commands you always allow    | `allowed-commands.toml`; delete a line to be asked again          |
| Files as they were before a change | `changes/`, one folder for each session, deleted with it    |
| What you used                | `usage.toml`, the last 7 days                                     |
| Theme, preferences, panels   | `settings.toml`                                                   |
| What the service did last    | `service.log`, without your messages or keys                      |

The files are in `%APPDATA%\rust-code` on Windows, `~/.config/rust-code` on Linux and
`~/Library/Application Support/rust-code` on macOS.

It is developed on Windows. Linux and macOS have not been tested yet.

The fonts from the design are optional; [assets/fonts](assets/fonts/README.md) lists them. Without
them the app uses the fonts of your system.

## What is where

| Path                                         | What it is                                            |
| -------------------------------------------- | ----------------------------------------------------- |
| [crates/common](crates/common)               | Types shared by every crate, and the protocol         |
| [crates/rust-code-gui](crates/rust-code-gui) | The desktop app                                       |
| [crates/service](crates/service)             | The service: sessions, providers, consent, storage     |
| [crates/agent](crates/agent)                 | The agent: talks to models, uses tools, finds skills  |
| [crates/rust-code-cui](crates/rust-code-cui) | The terminal app (placeholder)                        |
| [assets](assets)                             | Mascot images and the folder for fonts                |

[ARCHITECTURE.md](ARCHITECTURE.md) explains how the app and the service are put together and where to make a
change.

## Before you send a change

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the
formatting and runs clippy, the build and the tests.

The tests talk to a fake model on your own computer: they need no key and no internet.

## License

MIT
