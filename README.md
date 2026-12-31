<img alt="The icon of ferris-code: a crab with a terminal for a body" src="assets/icon/icon.png" width="96">

# ferris-code

A coding agent for the desktop, for projects in any language, with a small 3D crab for company. It is named
after the crab, Ferris, and written in Rust.

![The agent builds the site of a coffee shop, opens it next to the conversation, orders a flat white like a guest, sees that the total is wrong, repairs it and orders again](docs/images/films/panel/web-page.gif)

It is **open source** under the [MIT license](LICENSE), [everybody can help](CONTRIBUTING.md), and it is made with
[Claude Opus 5.6](#made-with-claude-opus-56).

> **Early days.** It runs on Windows and [on Linux](docs/using/where-it-runs/linux.md), where it is new. It isn't made for macOS; if you want to bring it there, [you are welcome](docs/developing/systems.md#another-system). The [terminal app](docs/using/where-it-runs/terminal.md) is new too.

## Everything next to the conversation

The panel on the right holds what the work is about, so you don't go looking for it in other programs. Each thing has its own tab,
and one button lets the panel fill the window.

- **Sites**: a [real browser](docs/using/panel/web-pages.md). The agent opens the site it is building, presses and writes there like a
  visitor, and repairs what doesn't work, as in the film above. You watch, and it asks before it looks or presses.
- **Documents**: [PDF, Word, Markdown, pictures and code](docs/using/panel/files.md), as soon as the agent makes them or you click their name.
- **Code**: open a file, press the **+** at a line and [say what should change there](docs/using/panel/files.md#write-to-the-agent-about-a-line).
- **Side chats**: [`/btw`](docs/using/using-the-agent.md#asking-on-the-side) asks something about the work and leaves the work alone.
- **And the rest**: the plan, the changes, git, the team, and the pages you design in [Ferris Studio](docs/using/panel/ferris-studio.md).

![A weather report opens as a PDF on the right, then a Word letter, a Markdown page and a picture, and a side chat answers a question about wind chill](docs/images/films/panel/documents-and-side-chat.gif)

## Ferris stays with you

Close the window and the agent goes on working. Ferris comes out on your desktop, walks along the bottom of your screen and
rides a skateboard. Pick him up and throw him, he doesn't mind. When the answer is ready he tells you, and one click takes you back to it.
You can send him home in **Settings → Appearance**.

![Ferris falls onto the taskbar, celebrates, skates, takes a nap, holds on to balloons while he is dragged, and says that the answer is ready](docs/images/films/app/ferris-on-the-desktop.gif)

## See it work

### From a failing test to a commit

The agent finds the mistake, shows you the change before it makes it, and runs the tests. You read what changed and commit it, all in one window.

![A test fails: the agent finds two swapped digits, asks before it changes the file and before it runs the tests, then the change is read and committed on the right](docs/images/films/agent/failing-test-to-commit.gif)

### Say it on the line itself

Open a file, press the **+** at a line, or pull it over more lines, and write what should change. The agent gets the file, the line and what stands in it.

![A note at line 4 of a weather report asks for a wider column, a second one at two other lines asks for whole degrees while the agent works, and both lines change in the open file](docs/images/films/panel/notes-on-code.gif)

### A team that shares the work

Ask for four agents and they take tasks from one list, work at the same time and write to each other. `/team` shows all of it, and you can
write to any of them while they work.

![Four agents build a small site: the shared list fills with ticks, one of them is told to show both °C and °F, and one finds a mistake that another repairs](docs/images/films/agent/team.gif)

### A plan before anything changes

In plan mode the agent only looks around. You read the plan next to the conversation, say what is missing, say yes, and see each step ticked.

![A plan opens on the right, the chance of rain is asked for and added, then the plan is approved and the agent makes the files it named](docs/images/films/agent/plan.gif)

### Ferris Studio

See your app before it is built. The agent draws its pages on a board. You move, resize and write on them with the mouse, or say what should be different.

![Three pages of a weather app on a board: a page is moved, a title is dragged, written again and pulled larger, a text gets a colour from the menu of the right click, then the agent turns every page from blue to orange](docs/images/films/panel/ferris-studio.gif)

### Settings you can find

Connect a provider, see what is left of its limits, choose the models of your agents, and give the app [another look](docs/using/themes.md).

![The pages of Settings: providers, usage and agents, then the row of themes slides past, Deep sea, Forest and Berry are tried, all six are shown at once, and the beach turns from dark to light](docs/images/films/app/settings-and-themes.gif)

### In the terminal too

The same agent, with the same sessions and models, also [runs in a terminal](docs/using/where-it-runs/terminal.md): install the app and type `ferris-code-cui`. It has your code sessions and your chats, and Ferris is there as well, in pixels.

![A session in the terminal: the sessions on the left, a repaired file in the conversation, the context, the tasks and the changes on the right, and a tiny Ferris under them](docs/images/screens/terminal/session.png)

### And more

<table>
  <tr>
    <td width="50%"><img alt="A PDF with a weather report open next to the conversation" src="docs/images/screens/document.png"><br><b>Documents</b> open next to the conversation</td>
    <td width="50%"><img alt="A question about wind chill answered on the right while the agent works on the left" src="docs/images/screens/side-chat.png"><br><b>Side chats</b>: <code>/btw</code> asks while the agent works</td>
  </tr>
  <tr>
    <td width="50%"><img alt="Five changed files chosen for a commit, with a message and the buttons Commit, Push and Pull request" src="docs/images/screens/git.png"><br><b>Git</b>: commit, push and pull requests</td>
    <td width="50%"><img alt="The list of providers in Settings, three of them connected" src="docs/images/screens/providers.png"><br><b>Providers</b>: connect the model you choose</td>
  </tr>
  <tr>
    <td width="50%"><img alt="Tokens and requests of each provider, with bars for what is left today" src="docs/images/screens/usage.png"><br><b>Usage</b>: what is left from each provider</td>
    <td width="50%"><img alt="A finished session in the light theme, with the change and the tests that pass" src="docs/images/screens/light-theme.png"><br><b>Every step</b> stays in the conversation</td>
  </tr>
</table>

## What it can do

- **Works in your project**: finds its way through the files, changes them, runs commands, and shows every step.
- **Asks first**: you see every change, command and web page before you agree, and you can undo what it wrote. Or turn on [full auto](docs/using/using-the-agent.md#full-auto), and it works to the end without a question.
- **Keeps commands in a sandbox**: they change only your project, can't open your personal files and have no internet, until you
  [say yes to more](docs/using/using-the-agent.md#the-sandbox). The page also says what a sandbox can't do.
- **Plans**: in plan mode it looks around and shows you a plan before anything changes.
- **Works as a team**: it sends helper agents, the built-in ones or your own, on the same model or on others you allow, up to 64 at work at the same time.
  They take the next task from a [shared list](docs/using/extending/agents.md#a-shared-list-of-tasks) by themselves.
  They [write to each other](docs/using/extending/agents.md#they-work-as-a-team) when one finds what another has to know, and you can talk to each of them.
- **Listens while it works**: tell it more at any moment and it goes on with both, or ask on the side with
  [`/btw`](docs/using/using-the-agent.md#asking-on-the-side), in a small chat that knows the work and leaves it alone.
- **Knows the web**: searches it, reads pages, and opens them next to the conversation, where it can also look at the site you are
  building.
- **Designs first**: in [Ferris Studio](docs/using/panel/ferris-studio.md) the agent draws the pages of your app on a board, where you
  can look around, try them and change them by hand, before anything is built.
- **Looks the way you like**: choose a [theme](docs/using/themes.md), or make your own: a folder with your colours and fonts, your GIF as the background and your own animated mascot.
- **Opens documents**: PDF, Word, Markdown and pictures open next to the conversation, without a browser or another program.
- **Takes pictures, and makes them**: paste a screenshot with `Ctrl+V` and ask about it, or ask for a picture when your provider has a model that
  makes them.
- **Works with git**: commit, push, change branches and start a pull request without leaving the app.
- **Uses your tools**: skills, project rules and MCP servers, also those made for Claude Code and those you sign in to.
- **Runs on the model you choose**: Groq, Claude, OpenAI, Gemini, Mistral, DeepSeek, everything on OpenRouter, your own computer
  with Ollama or Atomic Chat, or [any other provider](docs/using/providers.md#a-provider-of-your-own) you add in Settings. When the model has levels of effort, you pick how hard it thinks.
- **Works with the ChatGPT plan you have**: [sign in](docs/using/providers.md#with-your-chatgpt-plan) and use Go, Plus, Pro or Business without an API key.
- **Stays small**: about 100 MB in Task Manager while it works, [measured](docs/using/performance.md). A site or a design you open
  needs more, only while you see it.

## Start

Download it from [Releases](https://github.com/punctIT/ferris-code/releases):

- **Windows**: open `ferris-code-…-setup.exe`. It installs the app only for you, without an administrator, and the same file updates it or
  uninstalls it. [Getting started](docs/using/getting-started.md#on-windows) says what to do when Windows warns about it.
- **Ubuntu and Debian**: `sudo apt install ./ferris-code_*_amd64.deb`.
- **Other Linux systems**: unpack `ferris-code-…-linux-x64.tar.gz` and run `./install.sh`. [On Linux](docs/using/where-it-runs/linux.md) says what it needs.

Or build it yourself, with [Rust](https://rust-lang.org/tools/install) 1.95 or newer:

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
| [On Linux](docs/using/where-it-runs/linux.md)                | Install it there, what it needs, and what depends on your desktop |
| [In the terminal](docs/using/where-it-runs/terminal.md)      | The same agent without a window                                  |
| [Providers](docs/using/providers.md)                         | Connect a model, also one on another computer, and what it costs |
| [Working with the agent](docs/using/using-the-agent.md)      | What it asks, the sandbox, modes, plans, side chats, git, undo   |
| [Files and documents](docs/using/panel/files.md)             | PDF, Word, Markdown, pictures and code, with notes on a line     |
| [Ferris Studio](docs/using/panel/ferris-studio.md)           | Design the pages of your app on a board, and change them         |
| [Web pages](docs/using/panel/web-pages.md)                   | Search, sites in the panel, and pages the agent reads            |
| [Agents](docs/using/extending/agents.md)                     | Helper agents, how to talk to them, and how to write your own      |
| [Skills and rules](docs/using/extending/skills-and-rules.md) | Commands with `/`, skills and `AGENTS.md`                        |
| [MCP servers](docs/using/extending/mcp-servers.md)           | More tools for the model                                         |
| [Themes](docs/using/themes.md)                               | Colours, backgrounds, fonts and a mascot of your own             |
| [Your data](docs/using/your-data.md)                         | Where it is kept and what leaves your computer                   |
| [What it uses](docs/using/performance.md)                    | Memory, processor and graphics card, measured                    |
| [Architecture](docs/developing/architecture.md)              | How the parts work together                                      |
| [Development](docs/developing/development.md)                | Build it, check it, and where to make a change                   |
| [Windows and Linux](docs/developing/systems.md)              | Where the code of each system is, and how to add another         |
| [The installer](docs/developing/parts/installer.md)                | What makes the files for Windows and Linux, and how to make a release |

## Contribute

You can read all of it, change it for yourself and send back what you made better. You can also help without writing code: report
a problem or suggest something. [CONTRIBUTING.md](CONTRIBUTING.md) says how, and what isn't there yet.

## Made with Claude Opus 5.6

The code and the documentation were written with Claude Opus 5.6, the model from Anthropic, in Claude Code. A person decides
what the app does and how it looks, and tries every part of it. The project is independent: it doesn't belong to Anthropic or
to the Rust project.

## License

[MIT](LICENSE), © 2026 punctIT
