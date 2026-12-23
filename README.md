# ferris-code

A coding agent for the desktop, for projects in any language, with a small 3D crab for company. The name comes from
what it is written in: Rust. The app itself is called **rust-code**.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/session-light.png">
  <img alt="A session in rust-code: the agent found the mistake and asks before it changes the file" src="docs/images/session-dark.png">
</picture>

It is **open source** under the [MIT license](LICENSE), [everybody can help](CONTRIBUTING.md), and it is made with
[Claude Opus 5.6](#made-with-claude-opus-56).

> **Early days.** It is developed on Windows; Linux and macOS have not been tested yet. The terminal app is a placeholder.

## What it can do

- **Works in your project**: finds its way through the files, changes them, runs commands, and shows every step.
- **Asks first**: you see every change, command and web page before you agree, and you can undo what it wrote.
- **Plans**: in plan mode it looks around and shows you a plan before anything changes.
- **Sends helper agents**: the built-in ones, or your own, each with the model you want.
- **Opens web pages next to the conversation**: documentation, a video, or the site you are working on.
- **Uses your tools**: skills, project rules and MCP servers, also those made for Claude Code.
- **Runs on the model you choose**: Groq, Claude, OpenAI, Gemini, or your own computer with Ollama or Atomic Chat.
- **Stays small**: about 100 MB in Task Manager while it works, [measured](docs/performance.md). A site you open needs more, only
  while you see it.

## Start

You need [Rust](https://rust-lang.org/tools/install) 1.95 or newer.

```sh
git clone https://github.com/punctIT/ferris-code.git
cd ferris-code
cargo run --release -p rust-code-gui
```

Then connect a model in **Settings → Providers** and choose a folder. [Getting started](docs/getting-started.md) takes you
through your first task.

## Documentation

| Page                                              | What you find there                                              |
| ------------------------------------------------- | ---------------------------------------------------------------- |
| [Getting started](docs/getting-started.md)        | Install it, start it, give it a first task                       |
| [Providers](docs/providers.md)                    | Connect a model, also one on another computer, and what it costs |
| [Working with the agent](docs/using-the-agent.md) | What it asks, modes, plans, undo, long conversations             |
| [Agents](docs/agents.md)                          | Helper agents, and how to write your own                         |
| [Skills and rules](docs/skills-and-rules.md)      | Commands with `/`, skills and `AGENTS.md`                        |
| [Web pages](docs/web-pages.md)                    | Sites in the panel, and pages the agent reads                    |
| [MCP servers](docs/mcp-servers.md)                | More tools for the model                                         |
| [Your data](docs/your-data.md)                    | Where it is kept and what leaves your computer                   |
| [What it uses](docs/performance.md)               | Memory and processor, measured                                   |
| [Architecture](docs/architecture.md)              | How the parts work together                                      |
| [Development](docs/development.md)                | Build it, check it, and where to make a change                   |

## Contribute

You can read all of it, change it for yourself and send back what you made better. You can also help without writing code: report
a problem, suggest something, or try the app on Linux or macOS. [CONTRIBUTING.md](CONTRIBUTING.md) says how.

## Made with Claude Opus 5.6

The code and the documentation were written with Claude Opus 5.6, the model from Anthropic, in Claude Code. A person decides
what the app does and how it looks, and tries every part of it. The project is independent: it doesn't belong to Anthropic or
to the Rust project.

## License

[MIT](LICENSE), © 2026 punctIT
