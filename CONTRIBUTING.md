# Contributing

ferris-code is open source, and there are many ways to help: report a problem, suggest something, write a better text, send code.
A small fix needs no question first. Before something larger, open an [issue](https://github.com/punctIT/ferris-code/issues), so
that two people don't build the same thing.

## What would help

**Windows is the only system it is made for.** It doesn't work on Linux and macOS, and nobody is bringing it there now. If you
want to, you are welcome: [Another system](#another-system) says what is missing.

These are not there yet either:

| What                          | Today                                                                                       |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| A signature on the installer  | Windows warns about it, because a certificate costs money every year                        |
| Checks on GitHub              | Whoever sends a change runs them by hand; a workflow could do it for every pull request     |
| The terminal app              | `crates/ferris-code-cui` is only a placeholder                                              |
| The app in other languages    | All its texts are in English                                                                |
| Excel and PowerPoint          | The panel shows PDF, Word, Markdown, pictures and text                                      |
| Text in a PDF                 | It can't be selected, and a file with a password doesn't open                               |
| More from MCP servers         | The older `sse` links, and the prompts and files that some servers offer                    |
| More from the files of agents | `skills`, `hooks`, `mcpServers` and `maxTurns` are ignored; so are `allowed-tools` and `model` in a skill |

Something that bothers you while you use the app is just as good a place to begin.

## Report a problem

Open an [issue](https://github.com/punctIT/ferris-code/issues) and write:

1. what you did, what you expected and what happened instead;
2. your version of Windows, the provider and the model;
3. what `service.log` says about it: [Your data](docs/using/your-data.md) tells you where it is;
4. a picture, if it is something one can see.

Look through the log and the picture before you send them, because they can show the names of your files. Never put an API key in
an issue.

**A problem with safety**, such as a way to change a file or run a command without the user's yes, doesn't belong in public. Open
an issue that only says that you found one, and we will find a private way to talk.

## Send a change

You need Windows and [Rust](https://rust-lang.org/tools/install) 1.95 or newer.

1. Fork the repository, clone your fork and make a branch.
2. Start the app with `cargo run -p ferris-code-gui`. It starts the service by itself.
3. Make the change, and a test for it. The tests talk to a fake model on your own computer, so they need no key and no internet.
4. Run the checks. All three have to pass:

   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

5. If the change makes a page of the [documentation](docs/README.md) wrong, correct the page too.
6. Open a pull request that says what is different for the user, and why. If it looks different, add a picture in the dark theme
   and one in the light theme.

Keep to one thing in a pull request: it is easier to read, and it gets an answer sooner.

## Find your way

| You want to…                                      | Read                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------ |
| Understand how the parts work together            | [Architecture](docs/developing/architecture.md)                    |
| Add a tool, a command, a provider, a setting…     | [How to…](docs/developing/development.md#how-to)                   |
| Change what the agent does                        | [The agent](docs/developing/agent.md), in `crates/agent`           |
| Change sessions, keys or what is saved            | [The service](docs/developing/service.md), in `crates/service`     |
| Change what one sees                              | [The desktop app](docs/developing/desktop-app.md), in `crates/ferris-code-gui` |

## What we keep to

- **No comments in the code.** Good names do that work. What they can't say goes in the documentation.
- **Every file has one job** and sits in the folder it belongs to, with about seven files in a folder at most.
- **Any language.** The app is for all kinds of projects, so no text for the user or the model takes one for granted.
- **Short, plain texts in the app.** They never show what is only meant for developers.
- **The user can say no.** Whatever changes files, runs a command or leaves the project goes through `permission/`.
- **Keys stay in the credential store of the system**: never in a file, in the log or in a test.
- **Light.** Nothing is drawn or asked for when nothing changes, and every word sent to a model costs somebody something.

[Conventions](docs/developing/development.md#conventions) has the rest: imports, tests, and what is private.

You may use AI tools, as this project does. Read what they write and try it before you send it: the change is yours.

## Another system

Most of the code doesn't care which system it runs on. The parts that do sit in few places, and outside Windows most of them have
only a stand-in that does nothing. Nobody has checked that it builds there, so that is the first step.

| Part                                      | Where                                                     | Outside Windows                     |
| ----------------------------------------- | --------------------------------------------------------- | ----------------------------------- |
| Commands can't write outside the project  | `crates/agent/src/project/commands/project_lock/`         | No limit at all                     |
| Web pages and Ferris Studio in the panel  | `platform/web/`, with WebView2 in `edge/`                 | `missing.rs` says there is no engine |
| PDF files                                 | `platform/pdf/`                                           | `missing.rs`                        |
| Ferris and notices over other programs, and resting when the window is covered | `platform/screen/`   | `unsupported.rs`                    |
| Closing everything the app started        | `platform/process/`, `crates/agent/src/project/commands/process/process_group.rs` | Written, never tried       |
| Keys                                      | `crates/service/src/storage/keys.rs`                      | Never tried                         |

`platform/` is in `crates/ferris-code-gui/src/`. [How to…](docs/developing/development.md#how-to) says how to put a new system
next to Windows. It doesn't have to come all at once: a pull request for one of these parts is a good start.

## License

What you send is published under the license of the project, [MIT](LICENSE).
