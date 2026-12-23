# Contributing

ferris-code is open source and everybody can help: with code, but also with a problem you found, an idea, a better text or a
try on a system nobody has tried yet. You don't have to ask before a small fix. Before something larger, open an
[issue](https://github.com/punctIT/ferris-code/issues) first, so that nobody works for nothing.

## Where to begin

- **Try it on Linux or macOS.** It is developed on Windows, and the other two have not been tested yet.
- **Pick something that isn't there yet**: searching the web, signing in to MCP servers with a browser, web pages in the panel on
  Linux and macOS, keeping commands inside the project, the terminal app, another provider.
- **Fix what bothers you.** If you noticed it, somebody else did too.

[Architecture](docs/developing/architecture.md) explains how the parts work together, and [How to…](docs/developing/development.md#how-to) shows where to
make common changes, such as a new tool for the agent, a new setting or a new provider.

## Report a problem

Open an [issue](https://github.com/punctIT/ferris-code/issues) and write:

1. what you did, what you expected and what happened instead;
2. your system, and the provider and model you used;
3. a picture, if it is something you can see;
4. what `service.log` says about it. [Your data](docs/using/your-data.md) tells you where to find it.

Look through the log and the pictures before you send them: they can show the names of your files and folders. Never write an
API key in an issue.

**If it is about safety**, such as a way to read a file or run a command without the user's yes, don't describe it in public.
Open an issue that only says you found one, and we will find a private way to talk.

## Send a change

1. Fork the repository, clone your fork and make a branch.
2. Run the app with `cargo run -p ferris-code-gui`. You need Rust 1.95 or newer.
3. Make the change, with a test for it when it can have one.
4. Run the checks:

   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

   With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the formatting and runs
   clippy, the build and the tests. The tests talk to a fake model on your own computer: they need no key and no internet.
5. Open a pull request that says what changes for the user and why. If something looks different, add a picture of it in the
   dark and in the light theme.

One pull request for one thing is easier to read and gets an answer sooner.

## What we keep to

- The code has no comments. Good names do that work, and what they can't say goes in
  [Architecture](docs/developing/architecture.md).
- Every file has one job and sits in the module it belongs to.
- The app is for projects in any language, so nothing the user or the model reads takes one for granted.
- Texts in the app are short and in plain words. They never show what is only meant for developers.
- The app shows what the service tells it. Nothing is made up in the window.
- Whatever changes files, runs a command or leaves the project goes through `permission/`, so the user can say no.
- Keys stay in the credential store of the system: never in a file, in the log or in a test.

The rest, about imports, tests and what is private, is in [Conventions](docs/developing/development.md#conventions).

You can use AI tools, as this project does. Read what they write and try it before you send it: the change is yours.

## License

What you send is published under the same license as the project, [MIT](LICENSE).
