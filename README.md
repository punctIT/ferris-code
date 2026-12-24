<img alt="The icon of ferris-code: a crab with a terminal for a body" src="assets/icon/icon.png" width="96">

# ferris-code

A coding agent for the desktop, for projects in any language, with a small 3D crab for company. It is named
after the crab, Ferris, and written in Rust.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/session-light.png">
  <img alt="A session in ferris-code: the agent found the mistake and asks before it changes the file" src="docs/images/session-dark.png">
</picture>

It is **open source** under the [MIT license](LICENSE), [everybody can help](CONTRIBUTING.md), and it is made with
[Claude Opus 5.6](#made-with-claude-opus-56).

> **Early days.** It is developed on Windows; Linux and macOS have not been tested yet. The terminal app is a placeholder.

## What it can do

- **Works in your project**: finds its way through the files, changes them, runs commands, and shows every step.
- **Asks first**: you see every change, command and web page before you agree, and you can undo what it wrote. On Windows its
  commands can't write outside the project. Or turn on [full auto](docs/using/using-the-agent.md#full-auto), and it works to the end without a question.
- **Plans**: in plan mode it looks around and shows you a plan before anything changes.
- **Sends helper agents**: the built-in ones, or your own, each with the model you want.
- **Knows the web**: searches it, reads pages, and opens them next to the conversation, where it can also look at the site you are
  building.
- **Designs first**: in [Ferris Studio](docs/using/panel/ferris-studio.md) the agent draws the pages of your app on a board, where you
  can look around, try them and change them by hand, before anything is built.
- **Opens documents**: PDF, Word, Markdown and pictures open next to the conversation, without a browser or another program.
- **Takes pictures, and makes them**: paste a screenshot with `Ctrl+V` and ask about it, or ask for a picture when your provider has a model that
  makes them.
- **Works with git**: commit, push, change branches and start a pull request without leaving the app.
- **Uses your tools**: skills, project rules and MCP servers, also those made for Claude Code and those you sign in to.
- **Runs on the model you choose**: Groq, Claude, OpenAI, Gemini, Mistral, DeepSeek, everything on OpenRouter, or your own computer
  with Ollama or Atomic Chat. When the model has levels of effort, you pick how hard it thinks.
- **Stays small**: about 100 MB in Task Manager while it works, [measured](docs/using/performance.md). A site or a design you open
  needs more, only while you see it.

## Start

You need [Rust](https://rust-lang.org/tools/install) 1.95 or newer.

```sh
git clone https://github.com/punctIT/ferris-code.git
cd ferris-code
cargo run --release -p ferris-code-gui
```

Then connect a model in **Settings → Providers** and choose a folder. [Getting started](docs/using/getting-started.md) takes you
through your first task.

## Documentation

| Page                                                         | What you find there                                              |
| ------------------------------------------------------------ | ---------------------------------------------------------------- |
| [Getting started](docs/using/getting-started.md)             | Install it, start it, give it a first task                       |
| [Providers](docs/using/providers.md)                         | Connect a model, also one on another computer, and what it costs |
| [Working with the agent](docs/using/using-the-agent.md)      | What it asks, modes, plans, pictures, copying, git, undo         |
| [Files and documents](docs/using/panel/files.md)             | PDF, Word, Markdown, pictures and code in the panel              |
| [Ferris Studio](docs/using/panel/ferris-studio.md)           | Design the pages of your app on a board, and change them         |
| [Web pages](docs/using/panel/web-pages.md)                   | Search, sites in the panel, and pages the agent reads            |
| [Agents](docs/using/extending/agents.md)                     | Helper agents, and how to write your own                         |
| [Skills and rules](docs/using/extending/skills-and-rules.md) | Commands with `/`, skills and `AGENTS.md`                        |
| [MCP servers](docs/using/extending/mcp-servers.md)           | More tools for the model                                         |
| [Your data](docs/using/your-data.md)                         | Where it is kept and what leaves your computer                   |
| [What it uses](docs/using/performance.md)                    | Memory, processor and graphics card, measured                    |
| [Architecture](docs/developing/architecture.md)              | How the parts work together                                      |
| [Development](docs/developing/development.md)                | Build it, check it, and where to make a change                   |

## Contribute

You can read all of it, change it for yourself and send back what you made better. You can also help without writing code: report
a problem, suggest something, or try the app on Linux or macOS. [CONTRIBUTING.md](CONTRIBUTING.md) says how.

## Made with Claude Opus 5.6

The code and the documentation were written with Claude Opus 5.6, the model from Anthropic, in Claude Code. A person decides
what the app does and how it looks, and tries every part of it. The project is independent: it doesn't belong to Anthropic or
to the Rust project.

## License

[MIT](LICENSE), © 2026 punctIT
