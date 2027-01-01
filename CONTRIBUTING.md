# Contributing

ferris-code is open source, and there are many ways to help: report a problem, suggest something, write a better text, send code.
A small fix needs no question first. Before something larger, open an [issue](https://github.com/punctIT/ferris-code/issues), so
that two people don't build the same thing.

## What would help

**Try it on your Linux.** It was built and tried on Ubuntu 24.04, without a graphics card. How it does on other systems, desktops and
cards, only those who have them can say.

**macOS isn't there yet**, and nobody is bringing it there now. If you want to, you are welcome: [Another system](#another-system)
says where to start.

These are not there yet either:

| What                          | Today                                                                                       |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| A signature on the installer  | Windows warns about it, because a certificate costs money every year                        |
| Everything in the sandbox on Windows | `npm`, Docker and Git Bash don't work there, so the app asks to run them [without it](docs/using/using-the-agent.md#when-a-command-needs-more) |
| More in the terminal app      | It isn't in the installers, and [some things](docs/using/where-it-runs/terminal.md#what-only-the-window-has) are only in the window |
| The app in other languages    | All its texts are in English                                                                |
| Excel and PowerPoint          | The panel shows PDF, Word, Markdown, pictures and text                                      |
| Text in a PDF                 | It can't be selected, and a file with a password doesn't open                               |
| More from MCP servers         | The older `sse` links, and the prompts and files that some servers offer                    |
| More from the files of agents | `skills`, `hooks`, `mcpServers` and `maxTurns` are ignored; so are `allowed-tools` and `model` in a skill |

Something that bothers you while you use the app is just as good a place to begin.

## Report a problem

Open an [issue](https://github.com/punctIT/ferris-code/issues) and write:

1. what you did, what you expected and what happened instead;
2. your system and its version, on Linux also the desktop, then the provider and the model;
3. what `service.log` says about it: [Your data](docs/using/your-data.md) tells you where it is;
4. a picture, if it is something one can see.

Look through the log and the picture before you send them, because they can show the names of your files. Never put an API key in
an issue.

**A problem with safety**, such as a way out of the [sandbox](docs/using/using-the-agent.md#the-sandbox), or to change a file without the user's yes, doesn't belong in public. Open
an issue that only says that you found one, and we will find a private way to talk.

## Send a change

You need Windows or Linux, and [Rust](https://rust-lang.org/tools/install) 1.95 or newer. On Linux you also need
[a few packages](docs/developing/systems.md#build-it-on-linux).

1. Fork the repository, clone your fork and make a branch.
2. Start the app with `cargo run -p ferris-code-gui`. It starts the service by itself.
3. Make the change, and a test for it. The tests talk to a fake model on your own computer, so they need no key and no internet.
4. Run the checks. All three have to pass:

   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

5. If the change touches the files of one system, such as `linux.rs`, say on which systems you tried it. Nobody has them all, so it is fine
   to try it on one.
6. If the change makes a page of the [documentation](docs/README.md) wrong, correct the page too.
7. Open a pull request that says what is different for the user, and why. If it looks different, add a picture in the dark theme
   and one in the light theme.

GitHub runs [the same checks](docs/developing/development.md#checks-on-github) on Windows and on Linux. If one fails only on the system you don't have, say so in the
pull request and somebody will help.

Keep to one thing in a pull request: it is easier to read, and it gets an answer sooner.

## Find your way

| You want to…                                      | Read                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------ |
| Understand how the parts work together            | [Architecture](docs/developing/architecture.md)                    |
| See what each crate is for                        | [The crates](crates/README.md)                                     |
| Add a tool, a command, a provider, a setting…     | [How to…](docs/developing/development.md#how-to)                   |
| Change what the agent does                        | [The agent](docs/developing/parts/agent.md), in `crates/agent`           |
| Change what a command can reach                   | [The sandbox](docs/developing/parts/sandbox.md), in `crates/sandbox` |
| Change sessions, keys or what is saved            | [The service](docs/developing/parts/service.md), in `crates/service`     |
| Change something for one system                   | [Windows and Linux](docs/developing/systems.md)                    |
| Change what one sees                              | [The desktop app](docs/developing/parts/desktop-app.md), in `crates/ferris-code-gui` |

## What we keep to

- **No comments in the code.** Good names do that work. What they can't say goes in the documentation.
- **Every file has one job** and sits in the folder it belongs to, with seven files in a folder and 350 lines in a file at most.
- **One file, one system.** What only Windows or only Linux needs has a file of its own, and everything else is
  [shared](docs/developing/systems.md#the-rule).
- **Any language.** The app is for all kinds of projects, so no text for the user or the model takes one for granted.
- **Short, plain texts in the app.** They never show what is only meant for developers.
- **The user can say no.** Whatever changes files, runs a command or leaves the project goes through `permission/`.
- **Keys stay in the credential store of the system**: never in a file, in the log or in a test.
- **Light.** Nothing is drawn or asked for when nothing changes, and every word sent to a model costs somebody something.

[Conventions](docs/developing/development.md#conventions) has the rest: imports, tests, and what is private.

You may use AI tools, as this project does. Read what they write and try it before you send it: the change is yours.

## Another system

Most of the code doesn't care which system it runs on. The parts that do sit in few places, each with one file for Windows and one for Linux.
[Windows and Linux](docs/developing/systems.md) lists them all, says how each one works, and
[what macOS still needs](docs/developing/systems.md#another-system).

## License

What you send is published under the license of the project, [MIT](LICENSE).
